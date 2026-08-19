fn main() {
    napi_build::setup();
    println!("cargo:rerun-if-changed=../lodash-core/src/lib.rs");
}
