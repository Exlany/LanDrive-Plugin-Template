//! Example Track 2 GPUI view built with `landrive-plugin-ui-sdk`.
//!
//! Compile inside a Rust workspace that depends on `landrive-plugin-ui-sdk`
//! and bind to `contracts/plugins/wit/ui-view.wit` (`world gpui-view`).

use landrive_plugin_ui_sdk::{BuildError, DisplayListBuilder, RetainedDisplayList, Spacing, Tone};

/// Handler ID for the refresh action button.
pub const HANDLER_REFRESH: u64 = 1;

/// Renders a bounded native GPUI display list from the latest mirror revision.
pub fn render_inspector_view(
    mirror_revision: u64,
    indexed_count: u64,
    progress_per_mille: u16,
) -> Result<RetainedDisplayList, BuildError> {
    DisplayListBuilder::new(mirror_revision).column(Spacing::Sm, |col| {
        col.badge("沙箱视图 · 零 WASI", Tone::Success)
            .text(
                format!("已索引媒体条目：{indexed_count}"),
                Tone::Primary,
                true,
            )
            .progress("后台索引进度", progress_per_mille)
            .divider()
            .row(Spacing::Xs, |row| {
                row.button("刷新镜像", HANDLER_REFRESH, true, false)
                    .text(format!("镜像修订 #{mirror_revision}"), Tone::Muted, false);
            });
    })
}
