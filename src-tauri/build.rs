fn main() {
    for variable in [
        "SESSIONDOCK_BUILD_VERSION",
        "SESSIONDOCK_COMMIT_SHA",
        "SESSIONDOCK_GIT_BRANCH",
        "SESSIONDOCK_BUILD_DATE",
        "SESSIONDOCK_BUILD_NUMBER",
        "SESSIONDOCK_UPDATE_CHANNEL",
        "SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY",
    ] {
        println!("cargo:rerun-if-env-changed={variable}");
    }

    let mut attributes = tauri_build::Attributes::new();
    if cfg!(feature = "dev-edition")
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
    {
        attributes = attributes.windows_attributes(
            tauri_build::WindowsAttributes::new().window_icon_path("icons/dev/icon.ico"),
        );
    }
    tauri_build::try_build(attributes).expect("failed to build SessionDock platform resources");
}
