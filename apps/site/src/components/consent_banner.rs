use leptos::prelude::*;
use rangular::aot::HostCell;

use super::StaticHost;

include!(concat!(env!("OUT_DIR"), "/rangular/consent_banner_view.rs"));

#[component]
pub fn ConsentBanner() -> impl IntoView {
    consent_banner_view(HostCell::new(StaticHost))
}
