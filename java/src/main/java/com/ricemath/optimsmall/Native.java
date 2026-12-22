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
import java.nio.file.InvalidPathException;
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
            } catch (IllegalArgumentException | InvalidPathException e) {
                tried.add(named);
            }
        }
        Path packed = extract(file);
        if (packed != null) {
            try {
                return SymbolLookup.libraryLookup(packed, Arena.global());
            } catch (IllegalArgumentException e) {
                tried.add("the library packed in the jar");
            }
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add("the system library path");
        }
        throw new OptimSmallException("cannot load the C library " + file
            + ": set the system property " + PROPERTY + " or the environment variable "
            + ENVIRONMENT + " to the path of the file " + file + " (tried " + tried + ")");
    }

    private static Path extract(String file) {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(" ", "");
        String arch = System.getProperty("os.arch", "");
        String resource = "/native/" + os + "-" + arch + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-optim-small");
            Path target = dir.resolve(file);
            Files.copy(in, target);
            target.toFile().deleteOnExit();
            dir.toFile().deleteOnExit();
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
