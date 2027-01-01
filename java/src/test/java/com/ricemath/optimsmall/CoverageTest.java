package com.ricemath.optimsmall;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String snake) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char ch : snake.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return b.toString();
    }

    private static boolean hasFloat(Method m) {
        for (Class<?> t : m.getParameterTypes()) {
            if (t == float.class || t == float[].class || t.getSimpleName().endsWith("F32")) {
                return true;
            }
        }
        return false;
    }

    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_optimsmall.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Set<String> listed = new HashSet<>();
        Matcher r = Pattern.compile("`(rm_optimsmall_\\w+)`").matcher(readme);
        while (r.find()) {
            listed.add(r.group(1));
        }
        Matcher h = Pattern.compile("^(?:int32_t|size_t|const char \\*) (rm_optimsmall_\\w+)\\(", Pattern.MULTILINE)
            .matcher(header);
        int count = 0;
        int failed = 0;
        while (h.find()) {
            String name = h.group(1);
            count++;
            // The number forms of this language come with their own task.
            if ((name.endsWith("_ratio") || name.endsWith("_i64"))
                && header.contains(" " + name.substring(0, name.lastIndexOf('_')) + "(")) {
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = camel((f32 ? name.substring(0, name.length() - 4) : name).substring("rm_optimsmall_".length()));
            boolean found = listed.contains(name);
            for (Method m : OptimSmall.class.getDeclaredMethods()) {
                if (!java.lang.reflect.Modifier.isPublic(m.getModifiers())) {
                    continue;
                }
                if (!f32 && m.getName().equals(base) && !hasFloat(m)) {
                    found = true;
                }
                if (f32 && (m.getName().equals(base) && hasFloat(m) || m.getName().equals(base + "F32"))) {
                    found = true;
                }
            }
            if (!found) {
                System.out.println("FAIL: " + name + " has no Java method and no reason in java/README.md");
                failed++;
            }
        }
        if (count < 59) {
            System.out.println("FAIL: the header lists only " + count + " functions");
            failed++;
        }
        if (failed > 0) {
            System.exit(1);
        }
        System.out.println("coverage ok: " + count + " functions");
    }
}
