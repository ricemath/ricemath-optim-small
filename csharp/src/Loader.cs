using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>Finds the C library: the environment variable, the package, then the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_OPTIM_SMALL_LIB";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Native.Library + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Native.Library + ".dylib" : "lib" + Native.Library + ".so";
    }

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            installed = true;
            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
        }
    }

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X86 => "x86",
            Architecture.Arm => "arm",
            _ => "x64",
        };
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string file = FileName();
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException($"The file named by the environment variable {Variable} ('{env}') could not be loaded. The library file is named {file}.");
        }

        string[] folders =
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", Rid(), "native"),
            AppContext.BaseDirectory,
            Path.GetDirectoryName(assembly.Location) ?? string.Empty,
        };
        foreach (string folder in folders)
        {
            string candidate = Path.Combine(folder, file);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException($"The C library was not found. Set the environment variable {Variable} to the path of the file {file}, or put that file where the system looks for libraries.");
    }
}
