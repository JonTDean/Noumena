//! Procedural 32x32 pixel-art shapes for inventory items, placeables, and interactables.

use super::{Canvas, FL, GD, IR, LF, SH, SL, ST, WD, WH, WL};
use crate::render::life::icons::IconId;

pub(super) fn draw_item_or_placeable(c: &mut Canvas, id: IconId) -> bool {
    match id {
        IconId::Stone => {
            c.disc(16, 17, 9, ST);
            c.disc(13, 14, 5, SH);
            c.rects(&[(11, 21, 22, 24, SL)]);
        }
        IconId::Ore => {
            c.disc(16, 16, 9, SL);
            c.rects(&[
                (11, 11, 14, 14, GD),
                (18, 14, 21, 17, GD),
                (13, 19, 17, 22, FL),
            ]);
        }
        IconId::Timber => {
            c.rects(&[(6, 12, 25, 20, WD), (6, 12, 25, 14, WH)]);
            c.disc(25, 16, 4, WH);
            c.disc(25, 16, 2, WL);
        }
        IconId::CutStone => c.rects(&[(6, 8, 25, 23, ST), (7, 9, 24, 12, SH), (7, 20, 24, 22, SL)]),
        IconId::Planks => c.rects(&[
            (5, 8, 26, 12, WD),
            (6, 8, 25, 9, WH),
            (5, 14, 26, 18, WD),
            (6, 14, 25, 15, WH),
            (5, 20, 26, 24, WD),
            (6, 20, 25, 21, WH),
        ]),
        IconId::Rations => c.rects(&[
            (7, 10, 24, 24, [188, 144, 92, 255]),
            (9, 7, 22, 11, [224, 186, 128, 255]),
            (13, 14, 18, 21, LF),
        ]),
        IconId::Tool | IconId::Pickaxe => {
            c.line(8, 24, 22, 10, 2, WD);
            c.line(13, 7, 25, 19, 3, IR);
            c.rects(&[(20, 9, 23, 12, SH)]);
        }
        IconId::Axe => {
            c.line(8, 25, 22, 9, 2, WD);
            c.rects(&[(16, 7, 25, 16, IR), (22, 8, 25, 15, SH)]);
        }
        IconId::Wall => c.rects(&[
            (5, 6, 26, 25, SL),
            (6, 7, 14, 11, ST),
            (16, 7, 24, 11, SH),
            (10, 14, 18, 18, ST),
            (20, 14, 25, 18, SH),
            (6, 21, 14, 24, ST),
            (16, 21, 24, 24, SH),
        ]),
        IconId::Floor => c.rects(&[
            (5, 6, 26, 25, SL),
            (6, 7, 14, 15, SH),
            (17, 7, 25, 15, ST),
            (6, 17, 14, 24, ST),
            (17, 17, 25, 24, SH),
        ]),
        IconId::Track => c.rects(&[
            (6, 7, 25, 9, WD),
            (6, 13, 25, 15, WD),
            (6, 19, 25, 21, WD),
            (6, 25, 25, 27, WD),
            (9, 5, 11, 27, IR),
            (20, 5, 22, 27, IR),
        ]),
        IconId::Door => c.rects(&[
            (8, 5, 23, 27, WD),
            (10, 7, 21, 25, WH),
            (19, 15, 21, 17, GD),
        ]),
        IconId::StairUp | IconId::StairDown => {
            for i in 0..4 {
                let y = if id == IconId::StairUp {
                    22 - i * 4
                } else {
                    8 + i * 4
                };
                c.rects(&[(6 + i * 4, y, 25, y + 3, if i % 2 == 0 { SH } else { ST })]);
            }
        }
        IconId::Cot => c.rects(&[
            (5, 11, 26, 23, WD),
            (7, 13, 24, 21, [202, 212, 218, 255]),
            (7, 13, 12, 21, [166, 186, 206, 255]),
        ]),
        IconId::Lantern => c.rects(&[
            (13, 6, 18, 8, IR),
            (10, 9, 21, 23, GD),
            (12, 11, 19, 21, FL),
            (10, 23, 21, 26, IR),
        ]),
        IconId::Workbench => c.rects(&[
            (5, 10, 26, 15, WH),
            (7, 16, 10, 25, WL),
            (21, 16, 24, 25, WL),
            (10, 7, 17, 10, IR),
        ]),
        IconId::Hearth => {
            c.rects(&[(6, 12, 25, 26, ST), (10, 16, 21, 25, [48, 36, 30, 255])]);
            c.disc(16, 21, 4, FL);
            c.disc(16, 19, 2, GD);
        }
        IconId::Chest => c.rects(&[
            (6, 9, 25, 24, WD),
            (6, 14, 25, 16, IR),
            (14, 13, 17, 19, GD),
        ]),
        _ => return false,
    }
    true
}
