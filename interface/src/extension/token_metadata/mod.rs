use {
    crate::extension::{Extension, ExtensionType},
    tpl_token_metadata_interface::state::TokenMetadata,
};

impl Extension for TokenMetadata {
    const TYPE: ExtensionType = ExtensionType::TokenMetadata;
}
