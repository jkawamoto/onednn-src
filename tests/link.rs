use onednn_src as _;
use std::ffi::c_void;

unsafe extern "C" {
    fn dnnl_version() -> *const c_void;
}

#[test]
fn links_onednn() {
    assert!(!unsafe { dnnl_version() }.is_null());
}
