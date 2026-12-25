fn main() {
    println!("cargo:rerun-if-changed=../web");
    println!("cargo:rerun-if-env-changed=EFTD_VERSION");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icon/eftd.ico");
        res.set("ProductName", "Erin's First Tower Defence");
        res.set("FileDescription", "Erin's First Tower Defence");
        res.compile().expect("icon");
    }
}
