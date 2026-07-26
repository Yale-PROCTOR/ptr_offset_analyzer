pub trait RawPtrLoggerExt<T> {
    unsafe fn custom_ptr_offset(self, count: isize) -> Self;
}

impl<T> RawPtrLoggerExt<T> for *const T {
    unsafe fn custom_ptr_offset(self, count: isize) -> Self {
        if count < 0 {
            println!("[LOGGER] Negative pointer offset found: (*const T).offset({})", count);
        }
        unsafe { self.offset(count) }
    }
}

impl<T> RawPtrLoggerExt<T> for *mut T {
    unsafe fn custom_ptr_offset(self, count: isize) -> Self {
        if count < 0 {
            println!("[LOGGER] Negative pointer offset found: (*mut T).offset({})", count);
        }
        unsafe { self.offset(count) }
    }
}
