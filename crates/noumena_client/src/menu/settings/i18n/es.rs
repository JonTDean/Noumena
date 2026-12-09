//! Spanish (`es-ES`) localisation strings.

#[must_use]
pub fn lookup(key: &str) -> Option<&'static str> {
    Some(match key {
        "title.enter_world" => "Entrar en este mundo",
        "title.new_world" => "Nuevo mundo",
        "title.continue" => "Continuar",
        "title.load" => "Cargar archivo",
        "title.mods" => "Mods",
        "title.settings" => "Ajustes",
        "hud.avatar_mode" => "Modo Avatar",
        "hud.colony_mode" => "Modo Colonia",
        "hud.craft" => "Fabricar",
        "hud.pack" => "Mochila",
        "hud.orders" => "Órdenes",
        "hud.build" => "Construir",
        "hud.zones" => "Zonas",
        "hud.work" => "Trabajo",
        "hud.logistics" => "Logística",
        "hud.gate_atlas" => "Portal y Atlas",
        "hud.diplomacy" => "Diplomacia y Conflicto",
        "hud.settlement" => "Asentamiento Vivo",
        "settings.language" => "Idioma",
        "settings.color_vision" => "Visión del color",
        "settings.key_preset" => "Perfil de controles",
        "settings.ui_scale" => "Escala de interfaz",
        _ => return None,
    })
}
