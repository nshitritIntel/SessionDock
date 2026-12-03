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

    tauri_build::build()
}
