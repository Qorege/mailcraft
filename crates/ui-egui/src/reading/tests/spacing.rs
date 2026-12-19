// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! #1966: the room a message asks for in three old ways, drawn: `cellpadding`, Outlook's own
//! `mso-` spacing, and a bar of colour that holds nothing but has a height.
//!
//! The people and addresses are invented.

use super::{find, html_message, in_frame, lay_out};
use crate::reading::layout::{ItemKind, Laid};

fn laid(ctx: &egui::Context, html: &str) -> Laid {
    lay_out(ctx, &html_message(0, ("Fern Hollow", "orders@example.org"), "Your order", html), 600.0)
}

/// Where the text that starts with `start` is, from the top left of the message.
fn at(ctx: &egui::Context, html: &str, start: &str) -> egui::Pos2 {
    find(&laid(ctx, html), start).rect.min
}

#[test]
fn cellpadding_sets_in_the_text_of_cells_that_give_no_padding() {
    in_frame(false, |ctx| {
        let table = |pad: &str| format!("<table border=1 cellspacing=0 cellpadding={pad}><tr><td>Seed trays</td><td>£24.00</td></tr></table>");
        let (none, ten) = (at(ctx, &table("0"), "Seed trays"), at(ctx, &table("10"), "Seed trays"));
        assert!((ten.x - none.x - 10.0).abs() < 1.0 && (ten.y - none.y - 10.0).abs() < 1.0, "{none:?} {ten:?}");
        // A cell's own padding wins.
        let own = at(
            ctx,
            "<table border=1 cellspacing=0 cellpadding=10><tr><td style='padding:0'>Seed trays</td><td>£24.00</td></tr></table>",
            "Seed trays",
        );
        assert!((own.x - none.x).abs() < 1.0, "{own:?} {none:?}");
    });
}

#[test]
fn outlooks_own_padding_is_drawn_where_the_plain_one_is_missing() {
    in_frame(false, |ctx| {
        let cell = |style: &str| format!("<table border=1 cellspacing=0><tr><td style='{style}'>Order 42</td><td>Due</td></tr></table>");
        let alt = at(ctx, &cell("mso-padding-alt:6pt 12pt"), "Order 42");
        let plain = at(ctx, &cell("padding:6pt 12pt"), "Order 42");
        assert!((alt - plain).length() < 0.5, "{alt:?} {plain:?}");
        let both = at(ctx, &cell("padding:0;mso-padding-alt:40px"), "Order 42");
        assert!((both - at(ctx, &cell("padding:0"), "Order 42")).length() < 0.5);
    });
}

#[test]
fn an_empty_coloured_block_with_a_height_is_a_bar_above_its_card() {
    for dark in [false, true] {
        in_frame(dark, |ctx| {
            let laid = laid(ctx, "<div style='height:4px;background:#2da44e'></div><div style='border:1px solid #d0d7de'>Resolved</div>");
            let text = find(&laid, "Resolved").rect;
            let bars: Vec<egui::Rect> = laid
                .items
                .iter()
                .filter(|i| matches!(i.kind, ItemKind::Fill { .. }) && (i.rect.height() - 4.0).abs() < 0.5 && i.rect.width() > 500.0)
                .map(|i| i.rect)
                .collect();
            assert_eq!(bars.len(), 1, "{:?}", laid.items);
            assert!(bars.iter().all(|bar| bar.max.y <= text.min.y), "{bars:?} {text:?}");
        });
    }
}

#[test]
fn a_height_without_colour_makes_no_room() {
    in_frame(false, |ctx| {
        let plain = at(ctx, "<p>One</p><p>Two</p>", "Two");
        let spaced = at(ctx, "<p>One</p><div style='height:60px'></div><p>Two</p>", "Two");
        assert!((plain.y - spaced.y).abs() < 0.5, "{plain:?} {spaced:?}");
    });
}

#[test]
fn a_divider_cell_given_no_room_is_drawn_a_pixel_high() {
    for dark in [false, true] {
        in_frame(dark, |ctx| {
            let laid = laid(
                ctx,
                "<p>Above</p><table cellpadding=0 cellspacing=0 width=600><tr><td bgcolor=#cccccc style='font-size:1px;line-height:1px'>&nbsp;</td></tr></table><p>Below</p>",
            );
            let lines = laid
                .items
                .iter()
                .filter(|i| matches!(i.kind, ItemKind::Fill { .. }) && i.rect.width() > 500.0)
                .map(|i| i.rect.height())
                .collect::<Vec<_>>();
            assert!(lines.iter().any(|h| (h - 1.0).abs() < 0.5), "{lines:?}");
        });
    }
}

#[test]
fn card_spacer_rows_and_edge_padding_keep_their_room() {
    in_frame(false, |ctx| {
        let html = "<table bgcolor='#f4f4f4' cellpadding=0 cellspacing=0 width=600>\
            <tr><td align=center>\
              <table bgcolor='#ffffff' cellpadding=0 cellspacing=0 width=500>\
                <tr><td bgcolor='#ffffff' height=24></td></tr>\
                <tr><td style='padding:0 40px'>Header</td></tr>\
                <tr><td height=60></td></tr>\
              </table>\
            </td></tr>\
            <tr><td height=20></td></tr>\
            <tr><td>Footer</td></tr>\
          </table>";
        let out = laid(ctx, html);
        let card =
            out.items.iter().find(|i| matches!(i.kind, ItemKind::Fill { color, .. } if color == egui::Color32::WHITE)).expect("white card").rect;
        let header = find(&out, "Header").rect;
        let footer = find(&out, "Footer").rect;
        assert!((header.min.y - card.min.y - 24.0).abs() < 1.0, "{header:?} {card:?}");
        assert!(card.max.y - header.max.y >= 59.0, "{header:?} {card:?}");
        assert!((footer.min.y - card.max.y - 20.0).abs() < 1.0, "{footer:?} {card:?}");
        // Nested plain table padding at the top and bottom of a cell is preserved too.
        let nested = "<table bgcolor='#f4f4f4' cellpadding=0 cellspacing=0 width=600>\
            <tr><td style='padding:0'><table width='100%' cellpadding=0 cellspacing=0>\
              <tr><td style='padding:14px 0 40px 0'>Wrapped</td></tr>\
            </table></td></tr></table>";
        let nested_out = laid(ctx, nested);
        let outer = nested_out.items.iter().find(|i| matches!(i.kind, ItemKind::Fill { .. }) && i.rect.width() > 500.0).expect("outer fill").rect;
        let wrapped = find(&nested_out, "Wrapped").rect;
        assert!((wrapped.min.y - outer.min.y - 14.0).abs() < 1.0, "{wrapped:?} {outer:?}");
        assert!((outer.max.y - wrapped.max.y - 40.0).abs() < 1.0, "{wrapped:?} {outer:?}");
    });
}

#[test]
fn pill_buttons_rule_spacers_and_footer_stripe_heights_are_drawn() {
    in_frame(false, |ctx| {
        let html = "<table width=600 cellpadding=0 cellspacing=0>\
            <tr><td align='center'>\
              <div style='display:block;width:250px;height:42px;padding:0;border-radius:21px;background-color:#1c77c3'>\
                <a href='https://example.org/plan' style='display:block;color:#ffffff;font-size:15px;line-height:42px;text-decoration:none'>Choose plan</a>\
              </div>\
            </td></tr>\
            <tr><td height=48><div style='height:48px;border-bottom:3px solid #f0f0f0'></div></td></tr>\
            <tr><td align='center'>\
              <table width=600 height=60 bgcolor='#43324d' cellpadding=0 cellspacing=0>\
                <tr><td align='center' valign='middle'><p style='margin:0;color:#ffffff;font-size:12px;line-height:1.5'>Line one<br>Line two</p></td></tr>\
              </table>\
            </td></tr>\
          </table>";
        let out = laid(ctx, html);
        let pill = out
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Fill { color, radius } if color == egui::Color32::from_rgb(0x1c, 0x77, 0xc3) && (radius - 21.0).abs() < 0.5))
            .expect("pill fill")
            .rect;
        assert!((pill.width() - 250.0).abs() < 1.0, "{pill:?}");
        assert!((pill.height() - 42.0).abs() < 1.0, "{pill:?}");
        // Centered within the 600px outer table.
        assert!((pill.center().x - 300.0).abs() < 2.0, "{pill:?}");
        let pill_text = find(&out, "Choose plan").rect;
        assert!((pill_text.center().y - pill.center().y).abs() < 4.0, "{pill_text:?} {pill:?}");

        let stripe = out
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Fill { color, .. } if color == egui::Color32::from_rgb(0x43, 0x32, 0x4d)))
            .expect("stripe fill")
            .rect;
        assert!((stripe.height() - 60.0).abs() < 1.0, "{stripe:?}");
        // Divider cell kept its 48px room between the pill and the footer stripe.
        assert!((stripe.min.y - pill.max.y - 48.0).abs() < 2.0, "{pill:?} {stripe:?}");
        let footer_text = find(&out, "Line one").rect;
        assert!(footer_text.min.y - stripe.min.y >= 8.0, "{footer_text:?} {stripe:?}");
        assert!(stripe.max.y - footer_text.max.y >= 8.0, "{footer_text:?} {stripe:?}");
    });
}

#[test]
fn standalone_link_button_is_padded_rounded_and_spaced() {
    in_frame(false, |ctx| {
        let html = "<table bgcolor='#f4f4f4' width=600 cellpadding=0 cellspacing=0><tr><td bgcolor='#ffffff'>\
            <p>Above</p>\
            <div style='height:32px'></div>\
            <p style='text-align:center'><a href='https://example.org/go' style='padding:10px 24px;background-color:#2a9d63;color:#ffffff;border-radius:5px;text-decoration:none'>Get started</a></p>\
            <div style='height:32px'></div>\
            <p>Below</p>\
          </td></tr></table>";
        let out = laid(ctx, html);
        let btn = out
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Fill { color, radius } if color == egui::Color32::from_rgb(0x2a, 0x9d, 0x63) && (radius - 5.0).abs() < 0.5))
            .expect("button fill")
            .rect;
        let label = find(&out, "Get started").rect;
        assert!((label.min.x - btn.min.x - 24.0).abs() < 1.0, "{label:?} {btn:?}");
        assert!((label.min.y - btn.min.y - 10.0).abs() < 1.0, "{label:?} {btn:?}");
        assert!((btn.max.y - label.max.y - 10.0).abs() < 1.0, "{label:?} {btn:?}");
        assert!((btn.center().x - 300.0).abs() < 2.0, "{btn:?}");
        let above = find(&out, "Above").rect;
        let below = find(&out, "Below").rect;
        assert!(btn.min.y - above.max.y >= 31.0, "{above:?} {btn:?}");
        assert!(below.min.y - btn.max.y >= 31.0, "{btn:?} {below:?}");
    });
}
