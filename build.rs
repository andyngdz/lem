#[cfg(target_os = "windows")]
fn main() -> std::io::Result<()> {
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/lem.ico").compile()
}

#[cfg(not(target_os = "windows"))]
fn main() {}
