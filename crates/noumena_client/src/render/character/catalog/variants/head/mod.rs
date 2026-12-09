//! Combined 14-region head, face, and hair variant catalog (168 variants).

mod face;
mod hair;

pub const HEAD_CATALOG: [(&str, [&str; 12]); 14] = [
    face::HEAD,
    face::EYES,
    face::NOSE,
    face::MOUTH,
    face::EARS,
    face::FOREHEAD,
    face::TEETH,
    hair::HAIR_FRONT,
    hair::HAIR_BACK,
    hair::HAIR_SIDE,
    hair::HAIR_TOP,
    hair::BEARD,
    hair::MOUSTACHE,
    hair::EYEBROWS,
];
