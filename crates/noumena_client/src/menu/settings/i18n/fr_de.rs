//! French (`fr-FR`) and German (`de-DE`) localisation tables.

#[must_use]
pub fn lookup_fr(key: &str) -> Option<&'static str> {
    Some(match key {
        "title.enter_world" => "Entrer dans ce monde",
        "title.new_world" => "Nouveau monde",
        "title.continue" => "Continuer",
        "title.load" => "Charger une archive",
        "title.mods" => "Mods",
        "title.settings" => "Paramètres",
        "hud.avatar_mode" => "Mode Avatar",
        "hud.colony_mode" => "Mode Colonie",
        "hud.craft" => "Artisanat",
        "hud.pack" => "Sac",
        "hud.orders" => "Ordres",
        "hud.build" => "Construire",
        "hud.zones" => "Zones",
        "hud.work" => "Travail",
        "hud.logistics" => "Logistique",
        "hud.gate_atlas" => "Portail et Atlas",
        "hud.diplomacy" => "Diplomatie et Conflit",
        "hud.settlement" => "Colonie Vivante",
        "settings.language" => "Langue",
        "settings.color_vision" => "Vision des couleurs",
        "settings.key_preset" => "Commandes",
        "settings.ui_scale" => "Échelle de l'interface",
        _ => return None,
    })
}

#[must_use]
pub fn lookup_de(key: &str) -> Option<&'static str> {
    Some(match key {
        "title.enter_world" => "Diese Welt betreten",
        "title.new_world" => "Neue Welt",
        "title.continue" => "Fortsetzen",
        "title.load" => "Archiv laden",
        "title.mods" => "Mods",
        "title.settings" => "Einstellungen",
        "hud.avatar_mode" => "Avatar-Modus",
        "hud.colony_mode" => "Kolonie-Modus",
        "hud.craft" => "Herstellen",
        "hud.pack" => "Gepäck",
        "hud.orders" => "Befehle",
        "hud.build" => "Bauen",
        "hud.zones" => "Zonen",
        "hud.work" => "Arbeit",
        "hud.logistics" => "Logistik",
        "hud.gate_atlas" => "Tor & Atlas",
        "hud.diplomacy" => "Diplomatie & Konflikt",
        "hud.settlement" => "Lebendige Siedlung",
        "settings.language" => "Sprache",
        "settings.color_vision" => "Farbsehen",
        "settings.key_preset" => "Steuerung",
        "settings.ui_scale" => "UI-Skalierung",
        _ => return None,
    })
}
