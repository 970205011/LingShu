pub use crate::manifest::{
    INSTALL_METADATA_FILE, InstallMetadata, PluginCapabilities, PluginExecConfig, PluginManifest, PluginRestartPolicy,
    ensure_installable_manifest, parse_plugin_manifest, read_bundle_install_metadata,
    write_bundle_install_metadata, write_install_metadata,
};