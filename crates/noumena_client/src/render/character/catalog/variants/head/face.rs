//! Skull and facial feature variant catalogs (head, eyes, nose, mouth, ears, forehead, teeth).

pub(super) const HEAD: (&str, [&str; 12]) = (
    "head",
    [
        "oval",
        "round",
        "square",
        "broad",
        "heart",
        "diamond",
        "long",
        "tapered",
        "heavy-jaw",
        "feline",
        "canine",
        "reptilian",
    ],
);

pub(super) const EYES: (&str, [&str; 12]) = (
    "eyes",
    [
        "soft-round",
        "almond",
        "wide",
        "narrow",
        "upturned",
        "downturned",
        "hooded",
        "deep-set",
        "small",
        "slit",
        "luminous",
        "angular",
    ],
);

pub(super) const NOSE: (&str, [&str; 12]) = (
    "nose",
    [
        "straight",
        "button",
        "broad",
        "long",
        "short",
        "aquiline",
        "upturned",
        "rounded",
        "flat",
        "angular",
        "feline",
        "reptilian",
    ],
);

pub(super) const MOUTH: (&str, [&str; 12]) = (
    "mouth",
    [
        "relaxed",
        "soft-smile",
        "broad-smile",
        "downturned",
        "thin",
        "full",
        "bow",
        "asymmetric",
        "open",
        "round",
        "snout",
        "stern",
    ],
);

pub(super) const EARS: (&str, [&str; 12]) = (
    "ears",
    [
        "round",
        "small",
        "large",
        "pointed",
        "long-pointed",
        "swept",
        "fin",
        "scalloped",
        "cat",
        "tufted",
        "floppy",
        "rounded-beast",
    ],
);

pub(super) const FOREHEAD: (&str, [&str; 12]) = (
    "forehead",
    [
        "rounded",
        "broad",
        "narrow",
        "high",
        "low",
        "sloped",
        "flat",
        "angular",
        "faceted",
        "ridged",
        "heavy-brow",
        "scaled",
    ],
);

pub(super) const TEETH: (&str, [&str; 12]) = (
    "teeth",
    [
        "even",
        "small",
        "broad",
        "gap",
        "buck",
        "pointed",
        "upper-fangs",
        "lower-fangs",
        "short-tusks",
        "long-tusks",
        "serrated",
        "chipped",
    ],
);
