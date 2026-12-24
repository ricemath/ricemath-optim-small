//! Says if this processor has an x86-64 level. Usage: `cpu <x86-64-v3|x86-64-v4>`.
//! Exit 0: the processor has the level. Exit 3: it has not. Exit 2: bad argument.
//! The release workflow compiles this file with `rustc` and never links it to the library.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let ok = match level.as_str() {
        "x86-64-v3" => has_v3(),
        "x86-64-v4" => has_v4(),
        _ => {
            eprintln!("usage: cpu <x86-64-v3|x86-64-v4>");
            std::process::exit(2);
        }
    };
    println!("{level}: {}", if ok { "yes" } else { "no" });
    std::process::exit(if ok { 0 } else { 3 });
}
