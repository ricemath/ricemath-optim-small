package com.ricemath.optimsmall;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Finds the C library and calls its functions. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.optim-small.lib";
    static final String ENVIRONMENT = "RICEMATH_OPTIM_SMALL_LIB";
    private static final String LIBRARY = "ricemath_optim_small_capi";
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() {
    }

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = load();
        }
        return lookup;
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName(LIBRARY);
        List<String> tried = new ArrayList<>();
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
        }
        if (named != null && !named.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
            } catch (IllegalArgumentException e) {
                tried.add(named);
            }
        }
        Path packed = extract(file);
        if (packed != null) {
            try {
                Arena arena = Arena.ofShared();
                try {
                    SymbolLookup library = SymbolLookup.libraryLookup(packed, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        arena.close();
                        try {
                            Files.deleteIfExists(packed);
                            Files.deleteIfExists(packed.getParent());
                        } catch (IOException e) {
                            // deleteOnExit retries after all shutdown hooks have finished.
                        }
                    }));
                    return library;
                } catch (IllegalArgumentException e) {
                    arena.close();
                    throw e;
                }
            } catch (IllegalArgumentException e) {
                tried.add("the library packed in the jar");
            }
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add("the system library path");
        }
        throw new OptimSmallException("cannot load the C library for " + platform() + " (" + file + ")"
            + ": set the system property " + PROPERTY + " or the environment variable "
            + ENVIRONMENT + " to the path of the file " + file + " (tried " + tried + ")");
    }

    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) {
            os = "windows";
        } else if (os.startsWith("mac") || os.equals("darwin")) {
            os = "macos";
        } else {
            os = os.replace(" ", "");
        }
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static Path extract(String file) {
        String resource = "/native/" + platform() + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-optim-small");
            // deleteOnExit runs in reverse registration order, after library unload.
            dir.toFile().deleteOnExit();
            Path target = dir.resolve(file);
            target.toFile().deleteOnExit();
            Files.copy(in, target);
            return target;
        } catch (IOException e) {
            return null;
        }
    }

    private static MemoryLayout layout(Object arg) {
        if (arg instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (arg instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        } else if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        }
        return ValueLayout.ADDRESS;
    }

    /** Calls the C function name. The Java type of each argument gives its C type. */
    static Object invoke(String name, MemoryLayout result, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> {
            MemoryLayout[] types = new MemoryLayout[args.length];
            for (int i = 0; i < args.length; i++) {
                types[i] = layout(args[i]);
            }
            FunctionDescriptor fd = result == null
                ? FunctionDescriptor.ofVoid(types) : FunctionDescriptor.of(result, types);
            MemorySegment symbol = lookup().find(key).orElseThrow(
                () -> new OptimSmallException("the C library has no function " + key));
            return Linker.nativeLinker().downcallHandle(symbol, fd);
        });
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }
}
