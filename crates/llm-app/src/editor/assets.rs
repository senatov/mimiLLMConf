use gpui::{AssetSource, Result, SharedString};
use gpui_kit::assets::AllAssets;
use std::borrow::Cow;

pub(super) const APP_ICON: &str = "AppIcon.svg";

pub(super) struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON {
            return Ok(Some(Cow::Borrowed(include_bytes!(
                "../../assets/AppIcon.svg"
            ))));
        }
        AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut assets = AllAssets.list(path)?;
        if APP_ICON.starts_with(path) {
            assets.push(APP_ICON.into());
        }
        Ok(assets)
    }
}
