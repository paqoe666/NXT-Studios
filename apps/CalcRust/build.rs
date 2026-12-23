fn main() {
    println!("cargo:rerun-if-changed=assets/calcrust.ico");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS")
        .expect("Cargo must provide the target operating system");
    if target_os == "windows" {
        let mut resources = winres::WindowsResource::new();
        resources
            .set_icon("assets/calcrust.ico")
            .set("FileDescription", "CalcRust Cosmic Calculator")
            .set("ProductName", "CalcRust")
            .set("CompanyName", "NXT Studios");
        resources
            .compile()
            .expect("Failed to embed the CalcRust Windows icon");
    }
}
