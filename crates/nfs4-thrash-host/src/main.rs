//! 64-bit host smoke test for the THRASH driver.
//!
//! This proves the same core can be linked on x86_64 while the retail game
//! uses the i686 cdylib.

fn main() {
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
