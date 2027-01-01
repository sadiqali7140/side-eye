fn main() {
    slint_build::compile_with_config("ui/app.slint", slint_build::CompilerConfiguration::new().embed_resources(slint_build::EmbedResourcesKind::EmbedFiles)).expect("ui/app.slint");
    println!("cargo:rerun-if-changed=side-eye.ico");
    println!("cargo:rerun-if-changed=../data/lines");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("side-eye.ico").set("FileDescription", "Side-eye").set("ProductName", "Side-eye").set("LegalCopyright", "MIT License");
    // a Windows SDK that was unpacked rather than installed is not in the registry
    if let (Ok(sdk), Ok(v)) = (std::env::var("WindowsSdkDir"), std::env::var("WindowsSDKVersion")) { r.set_toolkit_path(&format!("{sdk}bin/{v}x64")); }
    r.compile().expect("program icon");
}
