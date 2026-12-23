package com.ricemath.optimsmall;

/** Checks canonical resource names and diagnostics in a separate JVM before any library is loaded. */
public final class LoaderTest {
    private LoaderTest() {
    }

    public static void main(String[] args) {
        if (args.length == 0) {
            String[][] cases = {
                {"Linux", "amd64", "linux-x86_64"},
                {"Linux", "arm64", "linux-aarch64"},
                {"Mac OS X", "x86_64", "macos-x86_64"},
                {"Darwin", "aarch64", "macos-aarch64"},
                {"Windows 11", "AMD64", "windows-x86_64"}
            };
            for (String[] row : cases) {
                System.setProperty("os.name", row[0]);
                System.setProperty("os.arch", row[1]);
                if (!Native.platform().equals(row[2])) {
                    throw new AssertionError("platform alias: " + row[0] + " " + row[1]);
                }
            }
            System.out.println("platform aliases ok");
            return;
        }
        System.setProperty("os.arch", "missing-test-arch");
        String platform = Native.platform();
        try {
            OptimSmall.version();
            throw new AssertionError("missing platform must fail");
        } catch (OptimSmallException e) {
            if (!e.getMessage().contains(platform) || !e.getMessage().contains(Native.PROPERTY)) {
                throw new AssertionError("missing platform diagnostic: " + e.getMessage(), e);
            }
        }
        System.out.println("missing platform diagnostic ok: " + platform);
    }
}
