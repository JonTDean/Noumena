//! Live step visibility and charter readout sync for the 4-step New Game wizard.

use bevy::prelude::*;

use super::{WizardReadout, WizardSection};
use crate::menu::actions::seed_from_text;
use crate::menu::pages::title::charter::{NewGameStep, PlayOrigin, SessionCharter};
use crate::menu::pages::title::{TitleState, TitleView};

pub(crate) fn sync_wizard(
    title: Res<TitleState>,
    charter: Res<SessionCharter>,
    mut sections: Query<(&WizardSection, &mut Node)>,
    mut readouts: Query<(&WizardReadout, &mut Text)>,
) {
    if title.view != TitleView::NewWorld {
        return;
    }
    for (sec, mut node) in &mut sections {
        let visible = match sec {
            WizardSection::Origin => charter.step == NewGameStep::Origin,
            WizardSection::FocusRow => {
                charter.step == NewGameStep::Origin && charter.origin == PlayOrigin::ColonyCharter
            }
            WizardSection::WorldSite => charter.step == NewGameStep::WorldSite,
            WizardSection::Roster => charter.step == NewGameStep::Roster,
            WizardSection::Manifest => charter.step == NewGameStep::Manifest,
            WizardSection::NextBtn => charter.step != NewGameStep::Manifest,
            WizardSection::EmbarkBtn => charter.step == NewGameStep::Manifest,
        };
        let target = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target {
            node.display = target;
        }
    }
    let cfg = title.draft.world_config();
    let seed = seed_from_text(&title.draft.word);
    let site_title = charter
        .embark_site
        .map_or("Surveying Continent...", |s| s.kind.name());
    let site_meta = charter.embark_site.map_or_else(
        || "Computing climate & rivers...".into(),
        |s| {
            let rv = if s.river { " · RIVER" } else { "" };
            format!(
                "ELEV Z {} · {}C · MOIST {}%{}",
                s.pos.z, s.temperature, s.moisture, rv
            )
        },
    );
    let founder_hdr = charter.roster.get(charter.selected_idx).map_or_else(
        || "World Survey — No Founding Roster".into(),
        |u| {
            let star = if u.is_hero { " [HERO]" } else { "" };
            format!(
                "{} of {} // {}{} ({})",
                charter.selected_idx + 1,
                charter.roster.len(),
                u.name,
                star,
                u.calling.label()
            )
        },
    );
    let founder_stats = charter.roster.get(charter.selected_idx).map_or_else(
        || "Proceed to Manifest to embark as an observer.".into(),
        |u| {
            format!(
                "Trait: {}  |  Mining {} · Craft {} · Logistics {} · Foraging {}",
                u.trait_name, u.mining, u.craft, u.logistics, u.foraging
            )
        },
    );
    let roster_summary = if charter.roster.is_empty() {
        "Observer only (0 units)".into()
    } else {
        charter
            .roster
            .iter()
            .map(|u| {
                if u.is_hero {
                    format!("{} [Hero · {}]", u.name, u.calling.label())
                } else {
                    format!("{} ({})", u.name, u.calling.label())
                }
            })
            .collect::<Vec<_>>()
            .join("  ·  ")
    };
    for (kind, mut text) in &mut readouts {
        let next = match kind {
            WizardReadout::OriginSummary => format!(
                "SELECTED // {} · {}",
                charter.origin.label(),
                if charter.origin == PlayOrigin::ColonyCharter {
                    charter.focus.label()
                } else {
                    "Fluid Tab Avatar/Colony switching"
                }
            ),
            WizardReadout::SiteTitle => site_title.to_uppercase(),
            WizardReadout::SiteTelemetry => site_meta.clone(),
            WizardReadout::FounderHeader => founder_hdr.clone(),
            WizardReadout::FounderStats => founder_stats.clone(),
            WizardReadout::ManifestOrigin => format!(
                "{} (Starts in {:?} Mode — Tab toggles anytime)",
                charter.origin.label(),
                charter.control_mode
            ),
            WizardReadout::ManifestWorld => format!(
                "\"{}\" (seed {}) · {}x{} · {} Z · {}",
                title.draft.word, seed, cfg.width, cfg.depth, cfg.levels, site_title
            ),
            WizardReadout::ManifestRoster => roster_summary.clone(),
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}
