//! Keeps the Linux programs starting on older distributions, whatever system builds them.
//!
//! A program asks for the newest version of each glibc function the building system has, and the loader refuses the whole
//! program when one is missing. glibc 2.43 gave `acosf`, `atan2f` and `log10f` new versions (only their error reporting
//! changed), so a launcher built there didn't open on Ubuntu 24.04. This crate is linked into the launcher, its helper
//! and the server: its own copy of each name jumps to the version every x86-64 glibc has.
//!
//! `pidfd_spawnp` and `pidfd_getpid` (2.39) are optional to Rust's standard library, but the linker doesn't mark them so.
//! An address of 0 is how the library sees that they are missing; it then starts programs the way it does on older systems.
//!
//! `tools/release/check-glibc.py` checks each Linux bundle. When it names another function, add it here.

macro_rules! oldest_version {
    ($($name:ident)*) => {$(
        // Hidden: exported, the loader would find this copy when it looks for glibc's, and it would jump to itself.
        #[unsafe(naked)]
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $name() {
            core::arch::naked_asm!(
                concat!(".hidden ", stringify!($name)),
                concat!(".symver yo3_oldest_", stringify!($name), ", ", stringify!($name), "@GLIBC_2.2.5"),
                concat!("jmp *yo3_oldest_", stringify!($name), "@GOTPCREL(%rip)"),
                options(att_syntax))
        }
    )*};
}
oldest_version!(acosf atan2f log10f);

core::arch::global_asm!(
    ".globl pidfd_spawnp", ".hidden pidfd_spawnp", ".set pidfd_spawnp, 0",
    ".globl pidfd_getpid", ".hidden pidfd_getpid", ".set pidfd_getpid, 0");

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    #[test]
    fn the_pinned_functions_answer_as_before() {
        assert!((black_box(0.5f32).atan2(black_box(0.25)) - 1.107_148_8).abs() < 1e-6);
        assert!((black_box(0.5f32).acos() - std::f32::consts::FRAC_PI_3).abs() < 1e-6);
        assert!((black_box(1000f32).log10() - 3.0).abs() < 1e-6);
        assert!(black_box(2f32).acos().is_nan());
    }

    #[test]
    fn programs_start_without_the_optional_functions() {
        let out = std::process::Command::new("echo").arg("started").output().unwrap();
        assert_eq!(out.stdout, b"started\n");
        assert_eq!(std::process::Command::new("/no/such/program").spawn().unwrap_err().kind(), std::io::ErrorKind::NotFound);
    }
}
