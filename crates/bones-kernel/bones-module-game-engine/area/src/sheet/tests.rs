use super::*;

/// A 96 px character sheet in the shape of a real one: walk rows with
/// explicit rects, an attack row in the shorthand, feet at (48, 78).
const CHARACTER_JSON: &str = r#"{"image":"robot.png","frame_size":[96,96],"origin_feet":[48,78],
    "animations":{
        "walk_left":{"fps":8,"loop":true,"rects":[[0,576,96,96],[96,576,96,96]]},
        "attack_up":{"fps":12,"rects":[[0,864,96,96],[96,864,96,96],[192,864,96,96],[288,864,96,96]]},
        "attack_down":{"fps":12,"row":8,"frames":4}
    }}"#;

/// A 4x2 RGBA image whose pixel (x, y) is `[x, y, 0, 255]`.
fn gradient_png() -> Vec<u8> {
    let pixels: Vec<u8> = (0..2u8)
        .flat_map(|y| (0..4u8).flat_map(move |x| [x, y, 0, 255]))
        .collect();
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 4, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    out
}

fn decode(png_bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    (
        info.width,
        info.height,
        buffer[..info.buffer_size()].to_vec(),
    )
}

fn tiny_sheet(animation: &str) -> SpriteSheet {
    SpriteSheet::parse(&format!(
        r#"{{"image":"g.png","frame_size":[2,1],"origin_feet":[1,1],
            "animations":{{"a":{animation}}}}}"#
    ))
    .unwrap()
}

#[test]
fn row_shorthand_expands_to_the_same_rects_as_explicit_ones() {
    let sheet = SpriteSheet::parse(CHARACTER_JSON).unwrap();
    let explicit = sheet.rects("attack_up").unwrap();
    let shorthand = SpriteSheet::parse(
        r#"{"image":"x","frame_size":[96,96],
            "animations":{"attack_up":{"row":9,"frames":4,"fps":12}}}"#,
    )
    .unwrap();
    assert_eq!(shorthand.rects("attack_up").unwrap(), explicit);
}

#[test]
fn an_animation_without_frames_or_a_name_is_an_error() {
    let sheet = tiny_sheet(r#"{"fps":1}"#);
    assert!(matches!(sheet.rects("a"), Err(SheetError::NoFrames(_))));
    assert!(matches!(
        sheet.rects("b"),
        Err(SheetError::UnknownAnimation(_))
    ));
}

#[test]
fn cut_strip_packs_frames_left_to_right_from_any_source_position() {
    let sheet = tiny_sheet(r#"{"fps":1,"rects":[[2,1,2,1],[0,0,2,1]]}"#);
    let strip = sheet.cut_strip(&gradient_png(), "a", (0, 0)).unwrap();
    let (w, h, pixels) = decode(&strip);
    assert_eq!((w, h), (4, 1));
    let xy: Vec<(u8, u8)> = pixels.chunks(4).map(|p| (p[0], p[1])).collect();
    assert_eq!(xy, [(2, 1), (3, 1), (0, 0), (1, 0)]);
}

#[test]
fn cut_strip_shift_moves_content_and_clears_what_it_uncovers() {
    let sheet = tiny_sheet(r#"{"fps":1,"rects":[[0,0,2,1]]}"#);
    let strip = sheet.cut_strip(&gradient_png(), "a", (1, 0)).unwrap();
    let (_, _, pixels) = decode(&strip);
    assert_eq!(&pixels[..4], &[0, 0, 0, 0]);
    assert_eq!(&pixels[4..], &[0, 0, 0, 255]);
}

#[test]
fn cut_strip_rejects_rects_outside_the_image() {
    let sheet = tiny_sheet(r#"{"fps":1,"rects":[[3,0,2,1]]}"#);
    assert!(matches!(
        sheet.cut_strip(&gradient_png(), "a", (0, 0)),
        Err(SheetError::RectOutOfBounds { .. })
    ));
}

#[test]
fn feet_shift_targets_the_requested_point() {
    let sheet = SpriteSheet::parse(CHARACTER_JSON).unwrap();
    assert_eq!(sheet.shift_feet_to((48, 62)), (0, -16));
}

#[test]
fn presentation_describes_the_cut_strip() {
    let sheet = SpriteSheet::parse(CHARACTER_JSON).unwrap();
    let presentation = sheet.presentation("attack_down", 7, [48, 48]).unwrap();
    assert_eq!(presentation.sprite.sprite_id, 7);
    assert_eq!(presentation.sprite.frame_count, 4);
    assert_eq!(presentation.frames_per_row, 4);
    assert_eq!((presentation.draw_w, presentation.draw_h), (48, 48));
    assert!(!presentation.looping);
    assert!((presentation.sprite.frame_duration - 1.0 / 12.0).abs() < 1e-6);
}

#[test]
fn asset_pack_resolves_images_and_sheets_by_id() {
    let pack = AssetPack::parse(
        r#"{"name":"P","author":"A","source":"https://x","license":"upstream/L.txt",
            "images":{"tile":"upstream/t.png"},
            "sheets":{"mob":{"image":"upstream/m.png","frame_size":[8,8],
                "animations":{"idle":{"row":0,"frames":2,"fps":4,"loop":true}}}}}"#,
    )
    .unwrap();
    assert_eq!(pack.image("tile").unwrap(), "upstream/t.png");
    assert_eq!(pack.sheet("mob").unwrap().rects("idle").unwrap().len(), 2);
    assert!(matches!(
        pack.image("mob"),
        Err(SheetError::UnknownAsset(_))
    ));
    let files: Vec<&str> = pack.files().collect();
    assert_eq!(files, ["upstream/t.png", "upstream/m.png"]);
}

#[test]
fn extruded_tiles_are_surrounded_by_their_own_edge_pixels() {
    // Two 2x2 tiles side by side: red on the left, blue on the right.
    let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    let mut pixels = Vec::new();
    for _ in 0..2 {
        pixels.extend(red.iter().chain(&red).chain(&blue).chain(&blue));
    }
    let mut source = Vec::new();
    let mut encoder = png::Encoder::new(&mut source, 4, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&pixels)
        .unwrap();

    let out = super::extrude_tiles(&source, 2, 1).unwrap();
    let mut decoder = png::Decoder::new(std::io::Cursor::new(out));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    assert_eq!((info.width, info.height), (8, 4));
    let at = |x: usize, y: usize| &buffer[(y * 8 + x) * 4..(y * 8 + x) * 4 + 4];
    // Each 4 px cell is one tile padded by its own colour, never its neighbour's.
    for y in 0..4 {
        assert!((0..4).all(|x| at(x, y) == red));
        assert!((4..8).all(|x| at(x, y) == blue));
    }
}

#[test]
fn a_character_sheet_parses_and_its_shorthand_matches_explicit_rects() {
    let sheet = SpriteSheet::parse(CHARACTER_JSON).unwrap();
    assert_eq!(sheet.origin_feet, Some([48, 78]));
    assert!(sheet.animation("walk_left").unwrap().looping);
    assert_eq!(sheet.rects("walk_left").unwrap()[1], [96, 576, 96, 96]);
    assert_eq!(sheet.rects("attack_down").unwrap()[3], [288, 768, 96, 96]);
}

#[test]
fn image_size_reads_the_header_and_the_transparent_pixel_is_clear() {
    assert_eq!(image_size(&gradient_png()).unwrap(), (4, 2));
    let (w, h, pixels) = decode(&transparent_pixel());
    assert_eq!((w, h, pixels), (1, 1, vec![0, 0, 0, 0]));
    assert!(image_size(b"not a png").is_err());
}

#[test]
fn a_row_of_frames_plays_from_the_sheet_with_the_feet_as_pivot() {
    let sheet = SpriteSheet::parse(CHARACTER_JSON).unwrap();
    let source = sheet
        .source("attack_down", Some((48, 64)))
        .unwrap()
        .unwrap();
    assert_eq!((source.x, source.y), (0, 768));
    // Feet at (48, 78) drawn where the cut strip would have moved them to
    // (48, 64): 14 px below the centre's usual anchor.
    assert_eq!(source.pivot, (48.0, 62.0));
    assert_eq!(
        sheet.source("walk_left", None).unwrap().unwrap().pivot,
        (48.0, 48.0)
    );
}

#[test]
fn frames_out_of_a_row_have_no_source() {
    let sheet = SpriteSheet::parse(
        r#"{"image":"x","frame_size":[8,8],"animations":{"zig":{"fps":1,"rects":[[0,0,8,8],[8,8,8,8]]}}}"#,
    )
    .unwrap();
    assert_eq!(sheet.source("zig", None).unwrap(), None);
}
