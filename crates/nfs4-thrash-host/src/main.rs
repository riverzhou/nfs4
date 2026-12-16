//! 64/32-bit host for the THRASH driver.
//!
//! With no arguments it runs the ABI smoke test.  With `--replay MANIFEST OUT`
//! it asks the driver core to render the reconstructed dump frame; the same
//! binary built for i686 and x86_64 exercises both driver builds.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && args[1] == "--modes" {
        unsafe {
            let d = &*nfs4_thrash_driver::about();
            let modes = d.modes as *const nfs4_thrash_driver::Mode;
            for i in 0..d.mode_count as usize {
                let m = &*modes.add(i);
                println!("{i}: {}x{}x{} fmt={}", m.width, m.height, m.bits, m.format);
            }
        }
        return;
    }
    if args.len() >= 4 && args[1] == "--replay" {
        nfs4_thrash_driver::replay::render(
            std::path::Path::new(&args[2]),
            std::path::Path::new(&args[3]),
        )
        .unwrap();
        println!("replayed {} -> {}", args[2], args[3]);
        return;
    }

    unsafe {
        assert_eq!(nfs4_thrash_driver::init(), 1);
        assert_eq!(nfs4_thrash_driver::is(), 1);
        assert_eq!(nfs4_thrash_driver::setvideomode(1, 0, 1), 1);
        let d = nfs4_thrash_driver::about();
        assert!(!d.is_null());
        let d = &*d;
        let modes = d.modes as *const nfs4_thrash_driver::Mode;
        let m1 = &*modes.add(1);
        println!(
            "descriptor: signature={:#x} size={} version={} modes={} mode1={}x{}@{}",
            d.signature, d.size, d.version, d.mode_count, m1.width, m1.height, m1.bits
        );
        let lock = nfs4_thrash_driver::lockwindow();
        assert!(!lock.is_null());
        let lock = &*lock;
        println!(
            "lock: data={:#x} stride={} format={} {}x{}",
            lock.data, lock.stride, lock.format, lock.width, lock.height
        );
        assert_eq!(
            nfs4_thrash_driver::unlockwindow(lock as *const _ as usize),
            1
        );
    }
}
