// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::io::Read;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{DynamicImage, GrayImage, ImageFormat, Luma, Rgb, RgbImage, RgbaImage};
use oxml_layout::font::WHOLE;

use super::super::pages::{Part, STACK};
use super::super::pdf;
use super::*;

/// `deck.pptx` after `change`.
fn deck_after(change: impl FnOnce(&mut OpcPackage)) -> Vec<u8> {
    changed(include_bytes!("../../../../tests/fixtures/slides/deck.pptx"), change)
}

/// `deck` after `change`.
fn changed(deck: &[u8], change: impl FnOnce(&mut OpcPackage)) -> Vec<u8> {
    let mut package = OpcPackage::from_reader(Cursor::new(deck)).unwrap();
    change(&mut package);
    let mut file = Cursor::new(Vec::new());
    package.write_to_buffer(&mut file).unwrap();
    file.into_inner()
}

/// Writes `to` in place of `from` in `part` of `package`.
fn put(package: &mut OpcPackage, part: &str, from: &str, to: &str) {
    let xml = String::from_utf8(package.get_part(part).unwrap().to_vec()).unwrap();
    assert!(xml.contains(from), "{part}: {from}");
    package.set_part(part, xml.replace(from, to).into_bytes());
}

/// Makes the text on the second slide of `package` one in a place that its layout has for it, with `properties` and `style`.
fn in_a_place(package: &mut OpcPackage, properties: &str, style: &str) {
    let slide = "/ppt/slides/slide2.xml";
    let place = r#"<p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr>"#;
    put(package, slide, r#"<p:cNvSpPr txBox="1"/><p:nvPr/>"#, place);
    put(package, slide, "<a:spAutoFit/>", "");
    let shape = format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="9" name=""/>{place}</p:nvSpPr><p:spPr/><p:txBody><a:bodyPr>{properties}</a:bodyPr><a:lstStyle>{style}</a:lstStyle><a:p/></p:txBody></p:sp></p:spTree>"#
    );
    put(package, "/ppt/slideLayouts/slideLayout7.xml", "</p:spTree>", &shape);
}

/// Puts the text on the second slide of `package` in a group from its corner, which goes `way` and is as large as `size` where
/// what is in it is as large as the slide.
fn in_a_group(package: &mut OpcPackage, way: &str, [width, height]: [u32; 2]) {
    let slide = "/ppt/slides/slide2.xml";
    let group = format!(
        r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="8" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm{way}><a:off x="0" y="0"/><a:ext cx="{width}" cy="{height}"/><a:chOff x="0" y="0"/><a:chExt cx="12192000" cy="6858000"/></a:xfrm></p:grpSpPr><p:sp>"#
    );
    put(package, slide, "<p:sp>", &group);
    put(package, slide, "</p:sp>", "</p:sp></p:grpSp>");
}

/// What `made` gives on a machine that has `fonts` alone.
fn on_machine<T>(fonts: &[Vec<u8>], made: impl FnOnce(office::Fonts) -> T) -> T {
    static MACHINES: AtomicUsize = AtomicUsize::new(0);
    let machine = MACHINES.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("gasho-gpui-fonts-{}-{machine}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (at, font) in fonts.iter().enumerate() {
        std::fs::write(folder.join(format!("{at}.ttf")), font).unwrap();
    }
    let made = made(office::Fonts::of(vec![folder.clone()]));
    let _ = std::fs::remove_dir_all(folder);
    made
}

/// What `made` gives with the stack that the process that reads a file has: rpptx, as the tests are built, takes more than
/// the thread of a test has.
fn on_its_stack<T: Send>(made: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().stack_size(STACK);
        let made = thread.spawn_scoped(scope, made).unwrap().join();
        made.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// The slide of a pptx with `its` on it, and no more of what a slide has.
fn slide_of(its: &str) -> HashMap<String, Arc<Vec<u8>>> {
    HashMap::from([("/ppt/slides/slide1.xml".to_owned(), part_of(its))])
}

/// A part of a pptx with `its` in it.
fn part_of(its: &str) -> Arc<Vec<u8>> {
    Arc::new(format!(r#"<p:sld xmlns:p="p" xmlns:a="{A}">{its}</p:sld>"#).into_bytes())
}

/// The PDF of the pptx `bytes` on such a machine.
fn pdf_on_machine(fonts: &[Vec<u8>], bytes: Vec<u8>) -> Vec<u8> {
    on_its_stack(|| on_machine(fonts, |machine| pdf_in(bytes, || machine))).unwrap()
}

/// The names of the fonts in `pdf`, each with its weight at its end where that is not the font's own.
fn fonts_of(pdf: &[u8]) -> BTreeSet<String> {
    let in_name = |character: char| character.is_ascii_alphanumeric() || character == '-';
    (String::from_utf8_lossy(pdf).split("/BaseFont /").skip(1))
        .map(|name| name.chars().take_while(|character| in_name(*character)).collect())
        .collect()
}

/// The pixels of the slide `page` of `pdf`, which is of 960 by 540 points, one for each: blue, green, red and opaque.
fn pixels(pdf: Vec<u8>, page: usize) -> Vec<[u8; 4]> {
    let pdf = pdf::open(pdf).unwrap();
    let part = Part {
        page,
        scale: 1.,
        x: 0,
        y: 0,
        width: 960,
        height: 540,
    };
    pdf::Drawing::new(&pdf).draw(&part).as_chunks::<4>().0.to_vec()
}

fn written(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    picture.write_to(&mut file, format).unwrap();
    file.into_inner()
}

/// The red, the green and the blue at each of `spots` on the slide `page` of `deck`.
fn colors<const N: usize>(deck: Vec<u8>, page: usize, spots: [(usize, usize); N]) -> [[u8; 3]; N] {
    let pixels = pixels(pdf_on_machine(&[], deck), page);
    spots.map(|(x, y)| {
        let [blue, green, red, _] = pixels[y * 960 + x];
        [red, green, blue]
    })
}

/// Whether something dark is in that part of a slide.
fn has_ink(pixels: &[[u8; 4]], down: &Range<usize>, across: Range<usize>) -> bool {
    let mut rows = pixels.chunks(960).skip(down.start).take(down.len());
    rows.any(|row| row[across.clone()].iter().any(|pixel| pixel[1] < 128))
}

/// Whether one slide looks as the other does.
fn is_as(is: &[[u8; 4]], its: &[[u8; 4]]) -> bool {
    let mut channels = is.as_flattened().iter().zip(its.as_flattened());
    channels.all(|(is, its)| is.abs_diff(*its) <= 3)
}

fn is_near(is: [u8; 3], its: [u8; 3]) -> bool {
    is.iter().zip(its).all(|(is, its)| is.abs_diff(its) <= 3)
}

/// What `part` of `package` calls `target`, a part of `kind`.
fn related(package: &mut OpcPackage, part: &str, kind: &str, target: &str) -> String {
    let kind = format!("http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}");
    package.get_or_create_part_rels(part).add(&kind, target)
}

/// What a slide has for a chart or a diagram, `its`, as large as the slide.
fn frame(kind: &str, its: &str) -> String {
    format!(
        r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="9" name=""/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="12192000" cy="6858000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/{kind}">{its}</a:graphicData></a:graphic></p:graphicFrame></p:spTree>"#
    )
}

/// The deck with a chart of `plots` over the whole of its second slide.
fn with_chart(plots: &str) -> Vec<u8> {
    deck_after(|package| {
        let (slide, chart) = ("/ppt/slides/slide2.xml", "/ppt/charts/chart1.xml");
        let xml = format!(
            r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><c:chart><c:autoTitleDeleted val="1"/><c:plotArea>{plots}</c:plotArea><c:plotVisOnly val="1"/></c:chart></c:chartSpace>"#
        );
        package.set_part(chart, xml.into_bytes());
        let kind = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
        package.content_types.add_override(chart, kind);
        let id = related(package, slide, "chart", chart);
        let its = format!(r#"<c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="{id}"/>"#);
        put(package, slide, "</p:spTree>", &frame("chart", &its));
    })
}

/// A series of a chart, `number` of them before it, with `values` for each of three names.
fn series(number: usize, values: [i32; 3]) -> String {
    let points = |its: [String; 3]| -> String {
        let its = its.into_iter().enumerate();
        its.map(|(at, its)| format!(r#"<c:pt idx="{at}"><c:v>{its}</c:v></c:pt>"#))
            .collect()
    };
    let names = points(["東京", "大阪", "名古屋"].map(String::from));
    let values = points(values.map(|its| its.to_string()));
    format!(
        r#"<c:ser><c:idx val="{number}"/><c:order val="{number}"/><c:cat><c:strRef><c:f>A</c:f><c:strCache><c:ptCount val="3"/>{names}</c:strCache></c:strRef></c:cat><c:val><c:numRef><c:f>B</c:f><c:numCache><c:formatCode>General</c:formatCode><c:ptCount val="3"/>{values}</c:numCache></c:numRef></c:val></c:ser>"#
    )
}

/// The two axes of a chart, the names along its bottom and the values along its left, called `one` and `other`.
fn axes(one: u32, other: u32) -> String {
    format!(
        r#"<c:catAx><c:axId val="{one}"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:tickLblPos val="nextTo"/><c:crossAx val="{other}"/><c:crosses val="autoZero"/></c:catAx><c:valAx><c:axId val="{other}"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:majorGridlines/><c:tickLblPos val="nextTo"/><c:crossAx val="{one}"/><c:crosses val="autoZero"/></c:valAx>"#
    )
}

// A workbook that a chart is of is a zip as the pptx is, and may have more in it. What is in a zip is told at its end.
#[test]
fn a_pptx_with_a_larger_zip_near_its_end_is_opened() {
    let end = [&b"PK\x05\x06"[..], &[0; 4], &1000_u16.to_le_bytes().repeat(2), &[0; 10]].concat();
    let deck = |has_one: bool| {
        deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            // Drawn smaller, unless the file is read as it is.
            put(package, slide, r#"sz="20000""#, r#"sz="20000" baseline="30000""#);
            if has_one {
                // One of a kind that is kept as it is.
                let part = "/ppt/media/media1.mp4";
                package.set_part(part, end.clone());
                package.content_types.add_override(part, "video/mp4");
                related(package, slide, "video", part);
            }
        })
    };
    assert!(deck(true).windows(end.len()).any(|its| its == end));
    let [with_one, without] = [true, false].map(|has_one| pixels(pdf_on_machine(&[], deck(has_one)), 1));
    assert!(is_as(&with_one, &without));
}

// PowerPoint tells when a comment was written without how far from UTC that is.
#[test]
fn a_pptx_with_comments_is_opened() {
    const OF_COMMENTS: &str = "http://schemas.microsoft.com/office/powerpoint/2018/8/main";
    let deck = deck_after(|package| {
        for (from, kind, target, content_type, xml) in [
            (
                "/ppt/slides/slide1.xml",
                "comments",
                "../comments/modernComment_100_0.xml",
                "application/vnd.ms-powerpoint.comments+xml",
                format!(
                    r#"<p188:cmLst xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p188="{OF_COMMENTS}"><p188:cm id="{{6B2D0FF4-9A5E-4A4C-8D53-0A3C2E0B7F11}}" authorId="{{0F8C7F35-5C7E-4E0B-9B56-5E6B0A5D2C11}}" created="2026-12-01T09:30:00.123"><pc:sldMkLst xmlns:pc="http://schemas.microsoft.com/office/powerpoint/2013/main/command"><pc:docMk/><pc:sldMk cId="0" sldId="256"/></pc:sldMkLst><p188:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="ja-JP"/><a:t>確認</a:t></a:r></a:p></p188:txBody></p188:cm></p188:cmLst>"#
                ),
            ),
            (
                "/ppt/presentation.xml",
                "authors",
                "authors.xml",
                "application/vnd.ms-powerpoint.authors+xml",
                format!(
                    r#"<p188:authorLst xmlns:p188="{OF_COMMENTS}"><p188:author id="{{0F8C7F35-5C7E-4E0B-9B56-5E6B0A5D2C11}}" name="A" initials="A" userId="A" providerId="None"/></p188:authorLst>"#
                ),
            ),
        ] {
            let part = OpcPackage::resolve_rel_target(from, target);
            package.set_part(&part, xml.into_bytes());
            package.content_types.add_override(&part, content_type);
            let kind = format!("http://schemas.microsoft.com/office/2018/10/relationships/{kind}");
            let id = package.get_or_create_part_rels(from).add(&kind, target);
            if from.contains("/slides/") {
                let its = format!(
                    r#"<p:extLst><p:ext uri="{{6950BFC3-D8DA-4A85-94F7-54DA5524770B}}"><p188:commentRel xmlns:p188="{OF_COMMENTS}" r:id="{id}"/></p:ext></p:extLst></p:sld>"#
                );
                put(package, from, "</p:sld>", &its);
            }
        }
    });
    assert!(pdf_on_machine(&[], deck).starts_with(b"%PDF"));
}

/// What is in the middle of the picture on the first slide with `file` in its place: blue, green and red.
fn drawn_of_picture(file: Vec<u8>) -> [u8; 3] {
    let deck = deck_after(|package| package.set_part("/ppt/media/image1.png", file));
    let [blue, green, red, _] = pixels(pdf_on_machine(&[], deck), 0)[120 * 960 + 180];
    [blue, green, red]
}

#[test]
fn a_picture_is_drawn_whatever_it_is_kept_as() {
    let pink = DynamicImage::from(RgbImage::from_pixel(40, 20, Rgb([255, 0, 255])));
    let deep = DynamicImage::from(pink.to_rgb16());
    let grey = DynamicImage::from(GrayImage::from_pixel(40, 20, Luma([128])));
    for (picture, format, its) in [
        (&pink, ImageFormat::Png, [255, 0, 255]),
        (&pink, ImageFormat::Gif, [255, 0, 255]),
        (&pink, ImageFormat::Bmp, [255, 0, 255]),
        (&pink, ImageFormat::WebP, [255, 0, 255]),
        (&pink, ImageFormat::Tiff, [255, 0, 255]),
        (&deep, ImageFormat::Png, [255, 0, 255]),
        (&grey, ImageFormat::Jpeg, [128, 128, 128]),
    ] {
        let drawn = drawn_of_picture(written(picture, format));
        assert!(
            drawn.iter().zip(its).all(|(is, its): (&u8, u8)| is.abs_diff(its) <= 3),
            "{format:?}: {drawn:?}"
        );
    }
}

/// `numbers`, each with its lowest byte first.
fn bytes(numbers: &[i32]) -> Vec<u8> {
    numbers.iter().flat_map(|its| its.to_le_bytes()).collect()
}

/// An EMF, 400 by 200 units large, that tells to do `steps`, each what it does and with what.
fn emf(steps: &[(i32, Vec<u8>)]) -> Vec<u8> {
    let step = |(kind, its): &(i32, Vec<u8>)| [bytes(&[*kind, its.len() as i32 + 8]), its.clone()].concat();
    let mut head = vec![
        0,
        0,
        400,
        200,
        0,
        0,
        40_000,
        20_000,
        i32::from_le_bytes(*b" EMF"),
        0x10000,
    ];
    head.extend([0, 0, 0, 0, 0, 0, 1000, 1000, 1000, 1000]);
    let last = (14, bytes(&[0, 0, 20]));
    let steps = [(1, bytes(&head))]
        .iter()
        .chain(steps)
        .chain([&last])
        .map(step)
        .collect::<Vec<_>>();
    steps.concat()
}

/// What makes a brush of `color` the one to fill with.
fn brush(color: i32) -> [(i32, Vec<u8>); 2] {
    [(39, bytes(&[1, 0, color, 0])), (37, bytes(&[1]))]
}

/// What makes the font `name`, whose letters are `size` units large, the one to write in, from where the line begins on.
fn written_in(name: &str, size: i32) -> [(i32, Vec<u8>); 3] {
    let mut font = bytes(&[2, -size, 0, 0, 0, 400, 0, 0]);
    let mut name: Vec<u16> = name.encode_utf16().collect();
    name.resize(32, 0);
    font.extend(name.into_iter().flat_map(u16::to_le_bytes));
    [(82, font), (37, bytes(&[2])), (22, bytes(&[24]))]
}

/// What fills a place, from a corner of it on and as large as is told, or combines a bitmap of two pixels with it.
fn filled(place: [i32; 4], combines: i32, pixels: Option<[[u8; 3]; 2]>) -> (i32, Vec<u8>) {
    let head = [
        &[0; 4][..],
        &place,
        &[combines, 0, 0],
        &[0x3F80_0000, 0, 0, 0x3F80_0000, 0, 0, 0, 0],
    ]
    .concat();
    let Some([left, right]) = pixels else {
        return (76, bytes(&[&head[..], &[0; 4]].concat()));
    };
    // The width and the height of what it is taken from, for one that is made as large as its place.
    let of_bitmap = [100 + 8, 40, 148, 8, 2, 1];
    let bitmap = [40, 2, 1, 1 | (24 << 16), 0, 0, 0, 0, 0, 0];
    let mut its = bytes(&[&head[..], &of_bitmap, &bitmap].concat());
    for [red, green, blue] in [left, right] {
        its.extend([blue, green, red]);
    }
    its.extend([0; 2]);
    (77, its)
}

/// What writes `text` from `[x, y]` on.
fn said(text: &str, [x, y]: [i32; 2]) -> (i32, Vec<u8>) {
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut its = bytes(&[0, 0, 0, 0, 1, 0, 0, x, y, text.len() as i32, 76, 0, 0, 0, 0, 0, 0]);
    its.extend(text.into_iter().flat_map(u16::to_le_bytes));
    its.resize(its.len().next_multiple_of(4), 0);
    (84, its)
}

/// What is on the first slide with `file` in the place of its picture, which is of 240 by 120 points from (60, 60) on.
fn slide_with(file: Vec<u8>) -> Vec<[u8; 4]> {
    let deck = deck_after(|package| package.set_part("/ppt/media/image1.png", file));
    pixels(pdf_on_machine(&[], deck), 0)
}

/// What draws a brush, a picture where that is black, and one where it is not.
const FILL: i32 = 0x00F0_0021;
const AND: i32 = 0x0088_00C6;
const OR: i32 = 0x00EE_0086;

// What makes the PDF draws the lines of an EMF, but no text of it and few of its fills.
#[test]
fn an_emf_is_drawn_with_its_text_and_its_fills() {
    let steps = [
        &brush(0x0000FF)[..],
        &[filled([200, 0, 200, 200], FILL, None)],
        &written_in("ＭＳ Ｐゴシック", 150),
        &[said("日", [20, 160])],
    ];
    let file = emf(&steps.concat());
    let slide = slide_with(file.clone());
    assert!(has_ink(&slide, &(70..170), 72..160), "its text");
    assert_eq!(slide[120 * 960 + 240][..3], [0, 0, 255], "blue, green and red");

    // In the colors of the slide's picture.
    let deck = deck_after(|package| {
        package.set_part("/ppt/media/image1.png", file);
        let slide = "/ppt/slides/slide1.xml";
        put(
            package,
            slide,
            r#"<a:blip r:embed="rId2"/>"#,
            r#"<a:blip r:embed="rId2"><a:grayscl/></a:blip>"#,
        );
    });
    let [grey] = colors(deck, 0, [(240, 120)]);
    assert!(is_near(grey, [76; 3]), "{grey:?}");
}

// A picture that can be seen through is told as two: where, and what.
#[test]
fn an_emf_is_seen_through_where_a_picture_in_it_is() {
    let [black, white, red] = [[0; 3], [255; 3], [255, 0, 0]];
    let whole = [0, 0, 400, 200];
    let steps = [
        &brush(0xFF0000)[..],
        &[
            filled(whole, FILL, None),
            filled(whole, AND, Some([white, black])),
            filled(whole, OR, Some([black, red])),
        ],
    ];
    let slide = slide_with(emf(&steps.concat()));
    let along = [90, 270].map(|x| slide[120 * 960 + x][..3].to_vec());
    assert_eq!(along, [[255, 0, 0], [0, 0, 255]], "blue, green and red");
}

// An equation has them in the font Symbol, a part of each on a line of its own.
#[test]
fn a_bracket_in_an_emf_is_made_of_lines_that_leave_room_for_what_is_in_it() {
    let steps = [&written_in("Symbol", 160)[..], &[said("\u{F0E9}", [200, 180])]];
    let slide = slide_with(emf(&steps.concat()));
    let is_dark = |x: usize, y: usize| slide[y * 960 + x][1] < 128;
    assert!(is_dark(182, 120), "its left");
    assert!(is_dark(199, 81), "its top");
    assert!(!is_dark(199, 120) && !is_dark(170, 120), "around it");
}

// They are in a font of their own, MT Extra, which few machines have.
#[test]
fn the_signs_of_an_equation_are_drawn_as_others_that_look_like_them() {
    let steps = [
        &written_in("MT Extra", 150)[..],
        &[said("\u{F049}", [20, 160]), said("\u{F072}", [220, 160])],
    ];
    let slide = slide_with(emf(&steps.concat()));
    assert!(has_ink(&slide, &(90..158), 72..160), "∩");
    // It goes over letters, and its line begins right over them.
    let arrow = 195..235;
    assert!(has_ink(&slide, &(150..162), arrow.clone()) && !has_ink(&slide, &(70..140), arrow));
}

// A pie of Microsoft Graph is made of these.
#[test]
fn a_part_of_a_pie_in_an_emf_goes_to_the_left_from_where_it_begins() {
    // From the right of a circle of 100 units to its top.
    let part = |x: i32| (47, bytes(&[x, 0, x + 200, 200, x + 200, 100, x + 100, 0]));
    // The second of them to the right.
    let steps = [&brush(0x0000FF)[..], &[part(0), (57, bytes(&[2])), part(200)]];
    let slide = slide_with(emf(&steps.concat()));
    let is_red = |x: usize, y: usize| slide[y * 960 + x][..3] == [0, 0, 255];
    assert!(is_red(145, 95) && !is_red(95, 145), "a quarter");
    assert!(!is_red(265, 95) && is_red(215, 145), "all but that");
}

#[test]
fn a_line_in_an_emf_is_as_wide_as_the_units_that_it_is_told_in_are_large() {
    let ten = 10_f32.to_bits() as i32;
    let red_beside = |pen: (i32, Vec<u8>)| {
        // Across the middle, in units ten times as large as those of the picture.
        let steps = [
            pen,
            (37, bytes(&[1])),
            (35, bytes(&[ten, 0, 0, ten, 0, 0])),
            (27, bytes(&[0, 10])),
            (54, bytes(&[40, 10])),
        ];
        let slide = slide_with(emf(&steps));
        [118, 119, 120, 121].map(|y| slide[y * 960 + 180][..3] == [0, 0, 255])
    };
    let pen = |width: i32| (38, bytes(&[1, 0, width, 0, 0x0000FF]));
    assert_eq!(red_beside(pen(1)), [true; 4]);
    // This one, and one that is told to be of the screen, are of a dot in any units.
    let of_screen = (95, bytes(&[1, 0, 0, 0, 0, 0, 1, 0, 0x0000FF, 0, 0]));
    for its in [pen(0), of_screen] {
        assert_eq!(red_beside(its), [false; 4]);
    }
}

// A picture that is seen in a place of another form is told with all that is around it, in one strip after another.
#[test]
fn an_emf_is_not_seen_where_it_is_told_to_leave_out_however_many_places_that_is() {
    let strips = (0..100).map(|at| (29, bytes(&[0, 2 * at, 200, 2 * at + 2])));
    let mut steps = brush(0x0000FF).to_vec();
    steps.extend(strips);
    steps.push(filled([0, 0, 400, 200], FILL, None));
    let slide = slide_with(emf(&steps));
    let is_red = |x: usize, y: usize| slide[y * 960 + x][..3] == [0, 0, 255];
    assert!([65, 120, 175].iter().all(|y| !is_red(120, *y) && is_red(240, *y)));
}

// As it is in one that was put in another: told once in the units of that, and then again in its own.
#[test]
fn a_place_that_an_emf_tells_twice_is_the_one_that_it_was_first() {
    let place = (30, bytes(&[0, 0, 200, 200]));
    let tenth = 0.1_f32.to_bits() as i32;
    let steps = [
        &brush(0x0000FF)[..],
        &[
            place.clone(),
            (35, bytes(&[tenth, 0, 0, tenth, 0, 0])),
            place,
            filled([0, 0, 4000, 2000], FILL, None),
        ],
    ];
    let is_red = |steps: &[(i32, Vec<u8>)], x: usize| slide_with(emf(steps))[120 * 960 + x][..3] == [0, 0, 255];
    let its = steps.concat();
    assert!(is_red(&its, 120) && !is_red(&its, 240));
    // But not once it is told that there is none.
    let steps = [&its[..3], &[(75, bytes(&[0, 5]))], &its[3..]];
    assert!(!is_red(&steps.concat(), 120));
}

#[test]
fn a_gradient_in_an_emf_is_filled_with_what_is_between_its_colors() {
    // From black at a corner to red at the one across from it.
    let corners = [[0, 0, 0, 0], [200, 200, 0xFF00, 0]];
    let its = [&[0, 0, 0, 0, 2, 1, 0][..], corners.as_flattened(), &[0, 1, 0]].concat();
    let slide = slide_with(emf(&[(118, bytes(&its))]));
    let [blue, green, red, _] = slide[120 * 960 + 120];
    assert!(is_near([red, green, blue], [128, 0, 0]), "{red} {green} {blue}");
}

// As older programs write it, and a short one that has nothing told of its place.
#[test]
fn the_text_of_an_emf_is_drawn_however_it_is_told() {
    let mut font = written_in("ＭＳ Ｐゴシック", 150);
    // Of Japanese.
    font[0].1[27] = 128;
    let mut old = said("", [20, 160]).1;
    old[36] = 2;
    old.extend([0x93, 0xFA, 0, 0]);
    let mut short = bytes(&[220, 160, 1, 0x100, 1, 0, 0]);
    short.extend([0xE5, 0x65, 0, 0]);
    let slide = slide_with(emf(&[&font[..], &[(83, old), (108, short)]].concat()));
    assert!(has_ink(&slide, &(70..170), 72..160), "in bytes");
    assert!(has_ink(&slide, &(70..170), 192..280), "short");
}

// Another version of a font may have fewer of them than the one that a picture was made with, and no PDF can be made with
// one that is not there.
#[test]
fn a_glyph_that_its_font_does_not_have_is_not_drawn() {
    let fonts_of = |glyph: u16| {
        let (kind, mut its) = said("a", [20, 160]);
        its[44..48].copy_from_slice(&0x10_i32.to_le_bytes());
        its[68..70].copy_from_slice(&glyph.to_le_bytes());
        let file = emf(&[&written_in("Carlito", 150)[..], &[(kind, its)]].concat());
        let mut letters = metafiles::Letters::of(&[], 0).unwrap();
        assert!(metafiles::drawn(&file, 240., &mut letters, &|its| its, &|_| None).is_some());
        letters.used().len()
    };
    assert_eq!([40, u16::MAX].map(fonts_of), [1, 0]);
}

// The older form of them, as an equation is in most of the old decks.
#[test]
fn a_wmf_is_drawn_with_its_text() {
    let shorts = |its: &[i32]| -> Vec<u8> { its.iter().flat_map(|its| (*its as i16).to_le_bytes()).collect() };
    let step = |kind: i32, its: Vec<u8>| [bytes(&[3 + its.len() as i32 / 2]), shorts(&[kind]), its].concat();
    let mut font = shorts(&[-150, 0, 0, 0, 400]);
    // Not slanted, underlined or struck, and of Japanese.
    font.extend([0, 0, 0, 128, 0, 0, 0, 0]);
    font.extend(encoding_rs::SHIFT_JIS.encode("ＭＳ Ｐゴシック").0.iter());
    font.push(0);
    let file = [
        vec![0xD7, 0xCD, 0xC6, 0x9A],
        shorts(&[0, 0, 0, 400, 200, 96, 0, 0, 0]),
        shorts(&[1, 9, 0x300, 0, 0, 2, 0, 0, 0]),
        step(0x02FC, shorts(&[0, 0xFF, 0, 0])),
        step(0x012D, shorts(&[0])),
        // Seen in a corner of it, and then in all of it again.
        step(0x0416, shorts(&[10, 10, 0, 0])),
        step(0x012C, shorts(&[0])),
        step(0x061D, shorts(&[0x21, 0xF0, 200, 200, 0, 200])),
        step(0x02FB, font),
        step(0x012D, shorts(&[1])),
        // 「日」, from its top.
        step(0x0521, [shorts(&[2]), vec![0x93, 0xFA], shorts(&[10, 20])].concat()),
        step(0, Vec::new()),
    ];
    let slide = slide_with(file.concat());
    assert!(has_ink(&slide, &(65..160), 72..160), "its text");
    assert_eq!(slide[120 * 960 + 240][..3], [0, 0, 255], "blue, green and red");
}

#[test]
fn a_spoiled_emf_or_wmf_is_no_more_than_not_drawn() {
    let whole = [0, 0, 400, 200];
    let steps = [
        &brush(0xFF0000)[..],
        &[filled(whole, FILL, None), filled(whole, AND, Some([[255; 3], [0; 3]]))],
        &written_in("Symbol", 160),
        &[said("\u{F0E9}A", [200, 180])],
    ];
    let file = emf(&steps.concat());
    let mut letters = metafiles::Letters::of(&[], 0).unwrap();
    let mut draw = |file: &[u8]| metafiles::drawn(file, 240., &mut letters, &|its| its, &|_| Some(vec![0])).is_some();
    assert!(draw(&file));
    for at in 0..file.len() {
        draw(&file[..at]);
        for its in [0, 0x7F, 0xFF] {
            let mut spoiled = file.clone();
            spoiled[at] = its;
            draw(&spoiled);
        }
    }
}

// As a WMF that is spoiled, whose first 4 bytes these are.
#[test]
fn a_picture_that_nothing_here_reads_does_not_go_without_a_mark() {
    let wmf = [&[0xD7, 0xCD, 0xC6, 0x9A][..], &[0; 60]].concat();
    assert_ne!(drawn_of_picture(wmf), [255; 3]);

    // One of what is not drawn here (a region that is filled), one told for GDI+ alone, and one with nothing in it.
    assert_ne!(drawn_of_picture(emf(&[(71, bytes(&[0; 14]))])), [255; 3]);
    let of_gdi_plus = emf(&[(70, [bytes(&[4]), b"EMF+".to_vec()].concat())]);
    assert_ne!(drawn_of_picture(of_gdi_plus), [255; 3]);
    assert_eq!(drawn_of_picture(emf(&[])), [255; 3]);
}

#[test]
fn a_picture_laid_side_by_side_is_of_its_own_size() {
    // 72 points across, red on its left and blue on its right.
    let halves = RgbImage::from_fn(96, 96, |x, _| Rgb(if x < 48 { [255, 0, 0] } else { [0, 0, 255] }));
    let deck = deck_after(|package| {
        // The first slide has it too, whole.
        package.set_part("/ppt/media/image1.png", written(&halves.into(), ImageFormat::Png));
        let slide = "/ppt/slides/slide3.xml";
        let id = package.get_or_create_part_rels(slide).add(
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            "../media/image1.png",
        );
        let behind = format!(
            r#"<p:cSld><p:bg><p:bgPr><a:blipFill><a:blip r:embed="{id}"/><a:srcRect/><a:tile tx="0" ty="0" sx="100000" sy="100000" flip="none" algn="tl"/></a:blipFill><a:effectLst/></p:bgPr></p:bg>"#
        );
        put(package, slide, "<p:cSld>", &behind);
    });
    let pixels = pixels(pdf_on_machine(&[], deck), 2);
    let along = [18, 54, 90, 126].map(|x| pixels[10 * 960 + x][0] > 128);
    assert_eq!(along, [false, true, false, true], "blue or not");
}

// No font of a machine need have these as outlines: macOS has theirs as pictures alone.
#[test]
fn an_emoji_is_drawn_in_outlines_on_any_machine() {
    let drawn = |emoji: &str| {
        let deck = deck_after(|package| put(package, "/ppt/slides/slide2.xml", "日", emoji));
        let pdf = pdf_on_machine(&[], deck);
        assert!(fonts_of(&pdf).contains("NotoEmoji"), "{emoji}: {:?}", fonts_of(&pdf));
        pixels(pdf, 1)
    };
    assert!(drawn("🚀") != drawn("📊"), "the same box in place of each");
    // By its number, as some apps have it.
    assert!(is_as(&drawn("&#x1F680;"), &drawn("🚀")));

    // On what the slide is made after alone.
    let deck = deck_after(|package| {
        let shape = r#"<p:sp><p:nvSpPr><p:cNvPr id="9" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:t>🚀</a:t></a:r></a:p></p:txBody></p:sp></p:spTree>"#;
        put(package, "/ppt/slideLayouts/slideLayout7.xml", "</p:spTree>", shape);
    });
    assert!(fonts_of(&pdf_on_machine(&[], deck)).contains("NotoEmoji"));

    // Whatever other font of the machine has it.
    let looks = [('⋅', 'あ'), ('🚀', 'い')].map(|(its, looks)| (u32::from(its), looks));
    let deck = deck_after(|package| {
        let both = r#"⋅</a:t></a:r><a:r><a:rPr sz="20000"/><a:t>🚀"#;
        put(package, "/ppt/slides/slide2.xml", "日", both);
    });
    let pdf = pdf_on_machine(&[office::with_characters("DejaVu Sans", false, looks)], deck);
    let fonts = fonts_of(&pdf);
    assert!(
        ["NotoEmoji", "DejaVuSans"]
            .iter()
            .all(|its| fonts.iter().any(|font| font.contains(its))),
        "{fonts:?}"
    );
}

// rpptx has one font for all of a run where its own has not all of it, and that of the emoji has no letters.
#[test]
fn a_character_is_drawn_in_the_font_of_its_text_whatever_is_beside_it() {
    let [_, bold] = office::own_font(LAST_RESORT);
    let machine = [office::renamed(&bold, "Test", false)];
    // How dark the left of the first character is.
    let ink = |text: &str, tells_direction: bool| -> u64 {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let fonts = r#"<a:rPr sz="20000"><a:latin typeface="Test"/><a:ea typeface="Test"/></a:rPr>"#;
            put(package, slide, r#"<a:rPr sz="20000"/>"#, fonts);
            put(package, slide, "日", text);
            // As PowerPoint does, but not everything else that makes a deck.
            for part in ["/ppt/presentation.xml", "/ppt/slideMasters/slideMaster1.xml"] {
                if !tells_direction {
                    put(package, part, r#" rtl="0""#, "");
                }
            }
        });
        let pixels = pixels(pdf_on_machine(&machine, deck), 1);
        let left = pixels.chunks(960).flat_map(|row| &row[100..200]);
        left.map(|[_, green, ..]| u64::from(255 - green)).sum()
    };
    for tells_direction in [true, false] {
        for (text, alone) in [
            ("A🚀", "A"),
            ("永🚀", "永"),
            // With which of its forms it is to have, and with what Windows has before a path that is copied.
            ("永\u{E0100}", "永"),
            ("A\u{202A}", "A"),
        ] {
            let [is, its] = [text, alone].map(|text| ink(text, tells_direction));
            assert!(
                its > 0 && is.abs_diff(its) * 50 < its,
                "{text}, {tells_direction}: {is} {its}"
            );
        }
    }
}

// rpptx would look for a character in its own fonts for Arabic, whose lines are twice as high, and for Chinese first.
#[test]
fn a_character_that_the_font_of_a_text_does_not_have_is_drawn_as_the_rest_of_it() {
    let run = |font: &str, text: &str| {
        drawn_with(&format!(
            r#"<a:p><a:r><a:rPr sz="20000"><a:latin typeface="{font}"/><a:ea typeface="{font}"/></a:rPr><a:t>{text}</a:t></a:r></a:p>"#
        ))
    };
    // One that ends no line.
    assert!(run("Calibri", "A\u{2011}") == run("Calibri", "A-"));
    assert!(run("Calibri", "中") == run(LAST_RESORT, "中"));
    // The letters of a Japanese font that the machine does not have, and of one in the place of which rpptx has another,
    // without all of those of Vietnamese.
    assert!(run("Nowhere", "A中") == run(LAST_RESORT, "A中"));
    assert!(run("Cambria", "Kế") == run(LAST_RESORT, "Kế"));
}

// PptxGenJS names one font for all of the scripts, which is most often one that has no Japanese.
#[test]
fn the_letters_beside_japanese_are_as_wide_as_in_a_text_of_their_own() {
    let run = |font: &str, text: &str| {
        format!(
            r#"<a:r><a:rPr sz="10000"><a:latin typeface="{font}"/><a:ea typeface="{font}"/></a:rPr><a:t>{text}</a:t></a:r>"#
        )
    };
    let drawn = |runs: &[String]| drawn_with(&format!("<a:p>{}</a:p>", runs.concat()));
    for other in ["々中", "Ⅱ"] {
        let apart = [run("Calibri", "A"), run(LAST_RESORT, other)];
        assert!(
            drawn(&[run("Calibri", &format!("A{other}"))]) == drawn(&apart),
            "{other}"
        );
    }
}

// Not each in the first font that has it: that of the app has some of the characters of Chinese, but not all.
#[test]
fn what_the_font_of_a_text_does_not_have_is_drawn_in_one_font() {
    let run = |font: &str, text: &str| {
        format!(
            r#"<a:r><a:rPr sz="10000"><a:latin typeface="{font}"/><a:ea typeface="{font}"/></a:rPr><a:t>{text}</a:t></a:r>"#
        )
    };
    let made = |font: Vec<u8>, runs: &[String]| {
        let deck = deck_after(|package| {
            let text = r#"<a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r>"#;
            put(package, "/ppt/slides/slide2.xml", text, &runs.concat());
        });
        pdf_on_machine(&[font], deck)
    };
    let drawn = |font: Vec<u8>, runs: &[String]| pixels(made(font, runs), 1);
    let latin = "Liberation Sans";
    // With other looks for its characters than the app's font has.
    let looks = [('中', 'あ'), ('们', 'い')].map(|(its, looks)| (u32::from(its), looks));
    let chinese = || office::with_characters("Microsoft YaHei", false, looks);
    let before = run(latin, "中") + "</a:p><a:p>";
    let whole = drawn(chinese(), &[before.clone(), run(latin, "1中们")]);
    let apart = [before, run(latin, "1"), run("Microsoft YaHei", "中们")];
    assert!(whole == drawn(chinese(), &apart));

    // A symbol of an equation, which none of those for the text of East Asia has.
    let looks = [('⋅', 'あ'), ('ℝ', 'い')].map(|(its, looks)| (u32::from(its), looks));
    let symbols = || office::with_characters("Segoe UI Symbol", false, looks);
    let apart = [run("Calibri", "A"), run("Segoe UI Symbol", "⋅ℝ"), run("Calibri", "B")];
    let pdfs = [made(symbols(), &[run("Calibri", "A⋅ℝB")]), made(symbols(), &apart)];
    let fonts = pdfs.each_ref().map(|its| fonts_of(its));
    let [is, its] = pdfs.map(|its| pixels(its, 1));
    // Where they are not the same: across, down, and what each has there.
    let others = (0..is.len()).filter(|at| is[*at] != its[*at]);
    let others: Vec<_> = others.map(|at| (at % 960, at / 960, is[at], its[at])).collect();
    let ends = [others.first(), others.last()];
    assert!(others.is_empty(), "{} pixels, {ends:?}, {fonts:?}", others.len());

    // The one that the theme has for Japanese, before that of the app.
    let theme = "ＭＳ Ｐゴシック";
    let japanese = || office::renamed(&office::own_font(theme)[1], theme, false);
    assert!(drawn(japanese(), &[run("Calibri", "中")]) == drawn(japanese(), &[run(theme, "中")]));
}

#[test]
fn a_text_that_goes_from_side_to_side_takes_all_of_its_width() {
    let drawn = |align: &str, wrap: &str, text: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"wrap="none""#, &format!(r#"wrap="{wrap}""#));
            let run = format!(r#"<a:pPr algn="{align}"/><a:r><a:rPr sz="8000"/><a:t>{text}</a:t></a:r>"#);
            put(package, slide, r#"<a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r>"#, &run);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    // The text is from 100 to 400 across, and its first line down to 180 at least. Each character is 76 wide.
    let is_as = |is: &[[u8; 4]], its: &[[u8; 4]], across: Range<usize>| {
        (100..180).all(|y| {
            let row = |of: &[[u8; 4]]| of[y * 960..][across.clone()].to_vec();
            let pixels = row(is).into_iter().zip(row(its));
            pixels
                .flat_map(|(is, its)| is.into_iter().zip(its))
                .all(|(is, its)| is.abs_diff(its) <= 3)
        })
    };
    // The second one goes on to another line, which is where it would be in any other text.
    for (align, wrap, text) in [("dist", "none", "日本"), ("just", "square", "日本語中")] {
        let [is, left, right] = [align, "l", "r"].map(|align| drawn(align, wrap, text));
        assert!(is_as(&is, &left, 90..176), "{align}: the first character");
        assert!(is_as(&is, &right, 324..410), "{align}: the last one");
        assert!(!is_as(&left, &right, 324..410));
    }
    // Its last line is as long as it is.
    assert!(drawn("thaiDist", "none", "日本") == drawn("l", "none", "日本"));
}

#[test]
fn a_text_that_goes_to_the_left_starts_from_the_right() {
    let drawn = |properties: &str, text: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"wrap="none""#, r#"wrap="square""#);
            let run = format!(
                r#"<a:pPr rtl="1" {properties}</a:pPr><a:r><a:rPr sz="4000"><a:latin typeface="Calibri"/></a:rPr><a:t>{text}</a:t></a:r>"#
            );
            put(package, slide, r#"<a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r>"#, &run);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    // The text is from 100 to 400 across, and each B is 22 wide.
    let [first, second] = [100..148, 148..196];

    // Its bullet is at the side, and each of its lines is 40 from there.
    let bullet = r#"marL="508000" indent="-508000" algn="r"><a:buChar char="B"/>"#;
    let list = drawn(bullet, "BBBBBBBB BBBBBBBB");
    assert!(has_ink(&list, &first, 384..400) && !has_ink(&list, &first, 360..378));
    for line in [&first, &second] {
        assert!(has_ink(&list, line, 340..360), "{line:?}");
    }
    assert!(!has_ink(&list, &second, 360..400));

    // What is after the tab takes the width that is left, and the last line is as long as it is.
    let justified = drawn(r#"algn="just">"#, "B B\tB B BBBBBBBB");
    assert!(has_ink(&justified, &first, 100..122) && !has_ink(&justified, &first, 124..304));
    assert!(has_ink(&justified, &first, 306..328));
    assert!(has_ink(&justified, &second, 380..400) && !has_ink(&justified, &second, 100..220));
}

#[test]
fn a_text_in_columns_goes_on_in_the_next_one_from_the_top() {
    let drawn = |columns: &str, paragraphs: &[&str]| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let body = r#"<a:bodyPr wrap="none" lIns="0" tIns="0" rIns="0" bIns="0"><a:spAutoFit/>"#;
            let of_columns = format!(r#"<a:bodyPr wrap="square" lIns="0" tIns="0" rIns="0" bIns="0" {columns}>"#);
            put(package, slide, body, &of_columns);
            let of = |text: &&str| format!(r#"<a:p><a:r><a:rPr sz="4000"/><a:t>{text}</a:t></a:r></a:p>"#);
            let text = r#"<a:p><a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r></a:p>"#;
            put(package, slide, text, &paragraphs.iter().map(of).collect::<String>());
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    // From 100 to 240 across, and from 260 to 400; from 100 to 400 down, which is six lines of 48.
    let two = r#"numCol="2" spcCol="254000""#;
    let eight = drawn(two, &["日"; 8]);
    for line in 0..6 {
        let down = 100 + line * 48..148 + line * 48;
        assert!(has_ink(&eight, &down, 100..140), "{line}");
        assert!(!has_ink(&eight, &down, 140..260), "{line}");
        assert_eq!(has_ink(&eight, &down, 260..300), line < 2, "{line}");
    }
    assert!(!has_ink(&eight, &(400..540), 0..960));

    // A line is as long as its column is wide.
    let long = drawn(two, &["日日日日"]);
    assert!(has_ink(&long, &(148..196), 100..140) && !has_ink(&long, &(100..148), 240..400));

    // One that the first has room for is as it would be without another.
    assert!(drawn(two, &["日"; 2]) == drawn("", &["日"; 2]));

    // From the right, for a language that is read from there.
    let first_on_right = drawn(&format!(r#"{two} rtlCol="1""#), &["日"; 8]);
    let down = 340..388;
    assert!(has_ink(&first_on_right, &down, 260..300) && !has_ink(&first_on_right, &down, 100..240));
    assert!(has_ink(&first_on_right, &(100..148), 100..140));

    // Lines that are close to each other, all of one paragraph: ten of them, of which the first column has no room for all.
    let close = r#"<a:pPr><a:lnSpc><a:spcPct val="70000"/></a:lnSpc></a:pPr><a:r>"#;
    let deck = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        put(package, slide, r#"wrap="none""#, &format!(r#"wrap="square" {two}"#));
        put(package, slide, "<a:r>", close);
        put(package, slide, r#"sz="20000""#, r#"sz="4000""#);
        put(package, slide, "日", &"日".repeat(30));
    });
    let close = pixels(pdf_on_machine(&[], deck), 1);
    let top = |across: Range<usize>| (0..540).find(|y| has_ink(&close, &(*y..y + 1), across.clone()));
    assert!(top(100..240).is_some() && top(100..240) == top(260..400));

    // In a group half as large as what is in it: the text is as large as it says.
    let deck = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        in_a_group(package, "", [6_096_000, 3_429_000]);
        put(package, slide, r#"wrap="none""#, &format!(r#"wrap="square" {two}"#));
        let one = r#"<a:p><a:r><a:rPr sz="4000"/><a:t>日</a:t></a:r></a:p>"#;
        let text = r#"<a:p><a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r></a:p>"#;
        put(package, slide, text, &one.repeat(4));
    });
    // Three lines of 48 in 150, in columns of 65 with 20 between them.
    let half = pixels(pdf_on_machine(&[], deck), 1);
    assert!(has_ink(&half, &(50..98), 74..90) && has_ink(&half, &(146..194), 50..90));
    assert!(has_ink(&half, &(50..98), 135..175) && !has_ink(&half, &(98..540), 91..960));
}

// PowerPoint has the shapes in a group as large as that makes them, but not their texts.
#[test]
fn a_text_in_a_group_is_as_large_as_it_says() {
    let drawn = |place: &dyn Fn(&mut OpcPackage), fill: &str| {
        let deck = deck_after(|package| {
            place(package);
            put(package, "/ppt/slides/slide2.xml", "<a:noFill/>", fill);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let its = drawn(
        &|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"x="1270000" y="1270000""#, r#"x="635000" y="317500""#);
            put(
                package,
                slide,
                r#"cx="3810000" cy="3810000""#,
                r#"cx="1905000" cy="952500""#,
            );
        },
        "",
    );
    assert!(has_ink(&its, &(25..540), 50..960));
    for fill in ["", "<a:noFill/>"] {
        let in_group = drawn(&|package| in_a_group(package, "", [6_096_000, 1_714_500]), fill);
        assert!(is_as(&in_group, &its), "{fill}");
    }

    // One that lies on its side is as wide and as high as it is seen, in one that is made less high alone.
    let turned = |package: &mut OpcPackage, place: &str| {
        let slide = "/ppt/slides/slide2.xml";
        put(package, slide, "<a:xfrm>", r#"<a:xfrm rot="5400000">"#);
        let own = r#"<a:off x="1270000" y="1270000"/><a:ext cx="3810000" cy="3810000"/>"#;
        put(package, slide, own, place);
    };
    let black = r#"<a:solidFill><a:srgbClr val="000000"/></a:solidFill>"#;
    for fill in [black, "<a:noFill/>"] {
        let of_group = r#"<a:off x="1270000" y="1270000"/><a:ext cx="3810000" cy="1270000"/>"#;
        let in_group = drawn(
            &|package| {
                turned(package, of_group);
                in_a_group(package, "", [12_192_000, 3_429_000]);
            },
            fill,
        );
        let its = r#"<a:off x="2222500" y="317500"/><a:ext cx="1905000" cy="1270000"/>"#;
        assert!(
            is_as(&in_group, &drawn(&|package| turned(package, its), fill)),
            "{fill}"
        );
    }

    // A chart is laid out as large as it is there.
    let of_chart = |change: &dyn Fn(&str) -> String| {
        let bars = format!(
            r#"<c:barChart>{}<c:axId val="1"/><c:axId val="2"/></c:barChart>{}"#,
            series(0, [1, 25, 3]),
            axes(1, 2)
        );
        let deck = changed(&with_chart(&bars), |package| {
            let slide = "/ppt/slides/slide2.xml";
            let xml = String::from_utf8(package.get_part(slide).unwrap().to_vec()).unwrap();
            let [from, to] = ["<p:graphicFrame>", "</p:spTree>"].map(|its| xml.find(its).unwrap());
            put(package, slide, &xml[from..to], &change(&xml[from..to]));
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let place = r#"<a:off x="0" y="0"/><a:ext cx="12192000" cy="6858000"/>"#;
    let half = r#"<a:off x="0" y="0"/><a:ext cx="6096000" cy="3429000"/>"#;
    let its = of_chart(&|frame| {
        assert!(frame.contains(place));
        frame.replace(place, half)
    });
    let in_group = of_chart(&|frame| {
        format!(
            r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="8" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm>{half}<a:chOff x="0" y="0"/><a:chExt cx="12192000" cy="6858000"/></a:xfrm></p:grpSpPr>{frame}</p:grpSp>"#
        )
    });
    assert!(is_as(&in_group, &its));
}

#[test]
fn a_text_goes_as_powerpoint_has_it_whichever_way_its_shape_does() {
    // What is on the second slide, with `shape` and `way` for its shape and `body` for how the text is in it.
    let drawn = |shape: &str, way: &str, body: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"prst="rect""#, &format!(r#"prst="{shape}""#));
            put(package, slide, "<a:xfrm>", &format!("<a:xfrm{way}>"));
            put(
                package,
                slide,
                r#"wrap="none" lIns="0""#,
                &format!(r#"wrap="square" {body}"#),
            );
            put(package, slide, r#"sz="20000""#, r#"sz="8000""#);
            put(package, slide, "日", "F");
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let inset = |points: u32| format!(r#"lIns="{}""#, points * 12_700);
    let none = inset(0);
    let plain = drawn("rect", "", &none);
    let upside_down = drawn("rect", r#" rot="10800000""#, &none);
    assert!(!is_as(&plain, &upside_down));

    // It is not mirrored, but goes to where its place in the shape does: from 75 across, of a shape that has it as far as
    // 225 of 300.
    assert!(is_as(&drawn("rect", r#" flipH="1""#, &none), &plain));
    assert!(is_as(
        &drawn("homePlate", r#" flipH="1""#, &none),
        &drawn("rect", "", &inset(75))
    ));
    // One that is upside down has its text so.
    for way in [r#" flipV="1""#, r#" flipH="1" flipV="1""#] {
        assert!(is_as(&drawn("rect", way, &none), &upside_down), "{way}");
    }
    let in_flipped = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        in_a_group(package, r#" flipH="1""#, [12_192_000, 6_858_000]);
        // As far from the right as it is from the left without that.
        put(package, slide, r#"<a:off x="1270000""#, r#"<a:off x="7112000""#);
        put(package, slide, r#"sz="20000""#, r#"sz="8000""#);
        put(package, slide, "日", "F");
    });
    assert!(is_as(&pixels(pdf_on_machine(&[], in_flipped), 1), &plain));

    // It is turned in its shape, or not with it.
    let [turned, level] = [r#" rot="10800000""#, r#" upright="1""#].map(|its| format!("{none}{its}"));
    assert!(is_as(&drawn("rect", "", &turned), &upside_down));
    for body in [turned, level] {
        assert!(is_as(&drawn("rect", r#" rot="10800000""#, &body), &plain), "{body}");
    }

    // One that is not has none of the two, and is in what is seen of its shape where that lies on its side.
    let level_in = |place: &str, size: &str, way: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"x="1270000" y="1270000""#, place);
            put(package, slide, r#"cx="3810000" cy="3810000""#, size);
            put(package, slide, "<a:xfrm>", &format!("<a:xfrm{way}>"));
            let body = r#"wrap="square" upright="1" rot="5400000""#;
            put(package, slide, r#"wrap="none""#, body);
            put(package, slide, r#"sz="20000""#, r#"sz="4000""#);
            put(package, slide, "日", "FF FF FF");
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let standing = level_in(r#"x="2540000" y="0""#, r#"cx="1270000" cy="3810000""#, "");
    for way in [r#" rot="5400000""#, r#" rot="16200000""#] {
        let place = [r#"x="1270000" y="1270000""#, r#"cx="3810000" cy="1270000""#];
        assert!(is_as(&level_in(place[0], place[1], way), &standing), "{way}");
    }

    // The lines of one are in the middle of its shape, each as it is from the others: this one is as long as all of them.
    let middle = drawn("rect", "", &format!(r#"{none} anchorCtr="1""#));
    let across = |its: &[[u8; 4]]| -> Vec<usize> {
        let columns = (0..960).filter(|x| has_ink(its, &(0..540), *x..x + 1));
        columns.collect()
    };
    let [is, was] = [across(&middle), across(&plain)];
    assert!(is.len().abs_diff(was.len()) <= 1);
    assert!((is[0] - 100).abs_diff(400 - is[is.len() - 1]) < 12, "{is:?}");
}

#[test]
fn a_text_without_a_fill_is_not_black() {
    let ink = |line: &str| -> Vec<[u8; 4]> {
        let pixels = drawn_with(&format!(
            r#"<a:p><a:r><a:rPr sz="20000">{line}<a:noFill/></a:rPr><a:t>日</a:t></a:r></a:p>"#
        ));
        let is_ink = |pixel: &[u8; 4]| pixel[..3] != [255; 3];
        pixels.into_iter().filter(is_ink).collect()
    };
    assert!(ink("").is_empty());
    // One that has a line around its characters alone: in the color of that.
    let red = ink(r#"<a:ln w="9525"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln>"#);
    assert!(!red.is_empty() && red.iter().all(|pixel| pixel[2] > 250));
}

// As the title of a slide in one of the looks that PowerPoint offers for a text: white, on a white slide.
#[test]
fn a_text_with_a_line_around_it_is_seen_on_a_slide_of_its_own_color() {
    let drawn = |line: &str, fill: &str| {
        drawn_with(&format!(
            r#"<a:p><a:r><a:rPr sz="20000"><a:ln w="50800">{line}</a:ln><a:solidFill>{fill}</a:solidFill></a:rPr><a:t>日</a:t></a:r></a:p>"#
        ))
    };
    let count = |pixels: &[[u8; 4]], its: [u8; 3]| {
        let is_it = |[blue, green, red, _]: &&[u8; 4]| is_near([*red, *green, *blue], its);
        pixels.iter().filter(is_it).count()
    };
    let red = r#"<a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#;
    let [white, blue] = ["FFFFFF", "0000FF"].map(|its| format!(r#"<a:srgbClr val="{its}"/>"#));
    assert!(count(&drawn(red, &white), [255, 0, 0]) > 300);
    // It is no more than around the text.
    let both = drawn(red, &blue);
    assert!(count(&both, [0, 0, 255]) > 3_000 && count(&both, [255, 0, 0]) > 300);
    assert_eq!(count(&drawn("<a:noFill/>", &white), [255; 3]), 960 * 540);
    // It would be seen through one that is not whole.
    let faint = r#"<a:srgbClr val="FFFFFF"><a:alpha val="50000"/></a:srgbClr>"#;
    assert_eq!(count(&drawn(red, faint), [255; 3]), 960 * 540);
}

#[test]
fn a_link_is_in_the_color_of_the_theme_with_a_line_under_it() {
    let of_text = |text: &str, attributes: &str, properties: &dyn Fn(&str) -> String| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let kind = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";
            let rels = package.get_or_create_part_rels(slide);
            let id = rels.add_external(kind, "https://example.com/");
            let its = format!(r#"<a:rPr sz="8000"{attributes}>{}</a:rPr>"#, properties(&id));
            put(package, slide, r#"<a:rPr sz="20000"/>"#, &its);
            put(package, slide, "日", text);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let drawn = |attributes: &str, properties: &dyn Fn(&str) -> String| of_text("日", attributes, properties);
    let red = r#"<a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#;
    let font = r#"<a:latin typeface="Calibri"/>"#;
    let color = r#"<a:solidFill><a:schemeClr val="hlink"/></a:solidFill>"#;
    let its = drawn(r#" u="sng""#, &|_| format!("{color}{font}"));
    assert!(
        its.iter()
            .any(|[blue, green, red, _]| *blue > 250 && *green < 5 && *red < 5)
    );
    for own in ["", red] {
        let link = drawn("", &|id| format!(r#"{own}{font}<a:hlinkClick r:id="{id}"/>"#));
        assert!(is_as(&link, &its), "{own}");
    }

    // PowerPoint tells of one that has been given a color of its own.
    let keeps = r#"<a:extLst><a:ext uri="{A12FA001-AC4F-418D-AE19-62706E023703}"><ahyp:hlinkClr xmlns:ahyp="http://schemas.microsoft.com/office/drawing/2018/hyperlinkcolor" val="tx"/></a:ext></a:extLst>"#;
    let keeps = |id: &str| format!(r#"{red}{font}<a:hlinkClick r:id="{id}">{keeps}</a:hlinkClick>"#);
    let its = |_: &str| format!("{red}{font}");
    assert!(is_as(&drawn("", &keeps), &drawn(r#" u="sng""#, &its)));
    let slanted = of_text("x", r#" u="sng" i="1""#, &its);
    assert!(is_as(&of_text("𝑥", "", &keeps), &slanted));
}

#[test]
fn a_text_that_goes_down_has_its_characters_of_east_asia_upright() {
    // From its right, 400 across, and from its top, 100 down.
    let going = |way: &str, text: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(
                package,
                slide,
                r#"wrap="none""#,
                &format!(r#"wrap="square" vert="{way}""#),
            );
            put(
                package,
                slide,
                r#"<a:rPr sz="20000"/>"#,
                r#"<a:rPr lang="ja-JP" sz="10000"/>"#,
            );
            put(package, slide, "日", text);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let drawn = |text: &str| going("eaVert", text);
    // How far that goes across, and how far down, where it is in `down` and `across`.
    let ink = |is_ink: &dyn Fn(usize, usize) -> bool, down: Range<usize>, across: Range<usize>| {
        let mut ink = [[usize::MAX, 0]; 2];
        for (x, y) in down.flat_map(|y| across.clone().map(move |x| (x, y))) {
            if is_ink(x, y) {
                for (of, at) in ink.iter_mut().zip([x, y]) {
                    *of = [of[0].min(at), of[1].max(at)];
                }
            }
        }
        ink
    };
    let of_text = |text: &str| {
        let pixels = drawn(text);
        ink(&|x, y| pixels[y * 960 + x][1] < 128, 0..540, 0..960)
    };
    let is_wide = |[[left, right], [top, bottom]]: [[usize; 2]; 2]| {
        assert!(left < right && top < bottom);
        right - left > bottom - top
    };
    // A line that joins two others goes down with them, and a letter lies on its side.
    for (text, expected) in [("一", true), ("ー", false), ("I", true)] {
        assert_eq!(is_wide(of_text(text)), expected, "{text}");
    }
    // All that is as high as a letter is upright in the other one, and what joins two others still goes down.
    let stacked = |text: &str| going("wordArtVertRtl", text);
    assert!(stacked("日ー") == drawn("日ー"));
    let pixels_of_letter = stacked("I");
    let letter = ink(&|x, y| pixels_of_letter[y * 960 + x][1] < 128, 0..540, 0..960);
    assert!(!is_wide(letter) && letter[0][0] > 300, "{letter:?}");
    // At the top right of its place, the middle of which is at 343 across and 150 down.
    let [[left, _], [_, bottom]] = of_text("。");
    assert!(left > 343 && bottom < 150, "{left} {bottom}");
    // Each has as much of the line as it is high, whatever its width is.
    let two = drawn("トト");
    let rows: Vec<bool> = (0..540).map(|y| has_ink(&two, &(y..y + 1), 0..960)).collect();
    let starts: Vec<usize> = (1..540).filter(|y| rows[*y] && !rows[y - 1]).collect();
    assert!(
        starts.len() == 2 && starts[1].abs_diff(starts[0] + 100) <= 1,
        "{starts:?}"
    );

    // A cell tells of it beside its text.
    for (way, expected) in [("", true), (r#" vert="eaVert""#, false)] {
        let deck = deck_after(|package| {
            let rest = "</a:t></a:r></a:p></a:txBody><a:tcPr";
            let [from, to] = [format!("品目{rest}"), format!("ー{rest}{way}")];
            put(package, "/ppt/slides/slide1.xml", &from, &to);
        });
        let pixels = pixels(pdf_on_machine(&[], deck), 0);
        let ink = ink(&|x, y| pixels[y * 960 + x][1].abs_diff(0xC0) > 40, 304..356, 64..176);
        assert_eq!(is_wide(ink), expected, "{way}");
    }
}

#[test]
fn what_is_after_a_tab_is_in_a_column() {
    // With `body` for how the text is in its place, 300 wide from 100 on or as wide as `width` tells, and with a stop at
    // each `inches`.
    let drawn = |inches: f64, [width, body]: [&str; 2], [run, text]: [&str; 2]| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let stops = format!(r#"defTabSz="{:.0}""#, inches * 914_400.);
            for part in ["/ppt/presentation.xml", "/ppt/slideMasters/slideMaster1.xml"] {
                put(package, part, r#"defTabSz="457200""#, &stops);
            }
            put(package, slide, r#"cx="3810000""#, &format!(r#"cx="{width}""#));
            put(package, slide, r#"wrap="none""#, &format!(r#"wrap="{body}""#));
            let calibri = format!(r#"<a:rPr {run}><a:latin typeface="Calibri"/></a:rPr>"#);
            put(package, slide, r#"<a:rPr sz="20000"/>"#, &calibri);
            put(package, slide, "日", text);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let as_it_is = ["3810000", "none"];
    // From a stop on.
    let column = |inches: f64, stop: usize, text: &str| -> Vec<_> {
        let pixels = drawn(inches, as_it_is, [r#"sz="4000""#, text]);
        pixels.chunks(960).flat_map(|row| row[100 + stop..].to_vec()).collect()
    };
    for (inches, stop, [one, other]) in [(0.5, 36, ["A\tB", "i\tB"]), (1., 72, ["A\tB", "AAA\tB"])] {
        assert!(column(inches, stop, one) == column(inches, stop, other), "{inches}");
        assert!(column(inches, stop, one) != column(inches, stop, "A"), "{inches}");
    }

    let [plain, alone, underlined] = [
        [r#"sz="4000""#, "A\t"],
        [r#"sz="4000""#, "A"],
        [r#"sz="4000" u="sng""#, "A\t"],
    ]
    .map(|run| drawn(0.5, as_it_is, run));
    assert!(plain == alone, "a box in place of it");
    // As the place to write a name in is.
    assert!(has_ink(&underlined, &(100..148), 126..134) && !has_ink(&plain, &(100..148), 126..134));

    // Four stops of a centimeter, which is no whole number of points: 113 from the side.
    let fourth = drawn(1. / 2.54, as_it_is, [r#"sz="4000""#, "A\t\t\t\tB"]);
    assert!(has_ink(&fourth, &(100..148), 213..235) && !has_ink(&fourth, &(100..148), 130..213));

    // Where there is less than an inch: a line that ends at the side of its place, and one that goes on.
    let narrow = drawn(1., ["635000", "square"], [r#"sz="1000""#, "A\tB"]);
    assert!(has_ink(&narrow, &(100..112), 110..150), "on another line");
    let run = [r#"sz="4000""#, "A\tB"];
    assert!(drawn(1., ["635000", "none"], run) == drawn(1., as_it_is, run));

    // What is in a place of its layout's has the stops of that, or of the master: each is told apart from the others.
    let in_place = |of_layout: &str, of_master: &str, own: &str| {
        let deck = deck_after(|package| {
            in_a_place(package, "", &format!("<a:lvl1pPr{of_layout}/>"));
            put(
                package,
                "/ppt/slideMasters/slideMaster1.xml",
                r#" defTabSz="457200""#,
                of_master,
            );
            let text = r#"<a:p><a:r><a:rPr sz="20000"/><a:t>日"#;
            let tabs = format!(r#"<a:p><a:pPr{own}/><a:r><a:rPr sz="4000"/><a:t>A{0}{0}B"#, '\t');
            put(package, "/ppt/slides/slide2.xml", text, &tabs);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let [half, inch] = [r#" defTabSz="457200""#, r#" defTabSz="914400""#];
    let its = in_place("", half, inch);
    assert!(its != in_place("", half, ""));
    assert!(its == in_place(inch, half, ""));
    assert!(its == in_place("", inch, ""));
}

// PowerPoint makes a text smaller as it is typed, and then tells how much smaller. python-pptx and PptxGenJS leave that to it.
#[test]
fn a_text_that_its_place_has_no_room_for_goes_out_of_it() {
    let drawn = |of_layout: &str, own: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            in_a_place(package, of_layout, "");
            put(package, slide, r#"bIns="0">"#, &format!(r#"bIns="0">{own}"#));
            put(package, slide, "日", "日日");
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let its = drawn("<a:noAutofit/>", "");
    for [of_layout, own] in [["<a:normAutofit/>", ""], ["<a:noAutofit/>", "<a:normAutofit/>"]] {
        assert!(drawn(of_layout, own) == its, "{of_layout}{own}");
    }
    for told in [r#"fontScale="50000""#, r#"lnSpcReduction="20000""#] {
        assert!(drawn("", &format!("<a:normAutofit {told}/>")) != its, "{told}");
    }
}

#[test]
fn a_list_that_the_layout_numbers_is_numbered_as_any_other() {
    let number = r#"<a:buAutoNum type="circleNumDbPlain"/>"#;
    let with = |style: &str, own: &str| {
        deck_after(|package| {
            in_a_place(package, "", style);
            let run = r#"<a:r><a:rPr sz="4000"/><a:t>日</a:t></a:r>"#;
            let text = r#"<a:p><a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r></a:p>"#;
            let paragraphs = [run, "<a:br/>", "", run].map(|its| format!("<a:p>{own}{its}</a:p>"));
            put(package, "/ppt/slides/slide2.xml", text, &paragraphs.concat());
        })
    };
    let of_layout = with(&format!("<a:lvl1pPr>{number}</a:lvl1pPr>"), "");
    let own = with("", &format!("<a:pPr>{number}</a:pPr>"));
    let xml = rewritten(&of_layout);
    assert!(xml.contains('②') && !xml.contains('③'), "{xml}");
    let [is, its] = [of_layout, own].map(|deck| pixels(pdf_on_machine(&[], deck), 1));
    assert!(is == its);
}

#[test]
fn a_line_with_nothing_in_it_is_as_high_as_its_break_is() {
    let a = r#"<a:r><a:rPr sz="4000"/><a:t>A</a:t></a:r>"#;
    let br = |size: u32| format!(r#"<a:br><a:rPr sz="{size}"/></a:br>"#);
    let paragraph = |its: &[&str]| drawn_with(&format!("<a:p>{}</a:p>", its.concat()));
    // The text is from 100 down, and each of its lines 48 high.
    let third = |pixels: &[[u8; 4]]| pixels[190 * 960..].to_vec();
    let [high, low] = [4000, 1000].map(br);
    let its = third(&paragraph(&[a, &high, a, &high, a]));
    assert!(its != third(&paragraph(&[a, &high, a])));
    assert!(its == third(&paragraph(&[a, &high, &high, a])));
    let tab = a.replace('A', "\t");
    assert!(its == third(&paragraph(&[a, &high, &tab, &high, a])));

    // What is under a tab alone is as far down as what is under a text.
    let under = |text: &str| -> Vec<[u8; 4]> {
        let run = format!(r#"<a:r><a:rPr sz="4000" u="sng"/><a:t>{text}</a:t></a:r>"#);
        let pixels = paragraph(&[a, &high, &run]);
        pixels.chunks(960).flat_map(|row| row[126..134].to_vec()).collect()
    };
    assert!(under("\t") == under("A\t"));
    assert!(under("\t").iter().any(|pixel| pixel[1] < 128));

    // The second line is 12 high, so that the third is 60 below the first.
    let pixels = paragraph(&[a, &high, &low, a]);
    let line = |from: usize| pixels[from * 960..][..40 * 960].as_flattened();
    let mut channels = line(100).iter().zip(line(160));
    assert!(channels.all(|(is, its)| is.abs_diff(*its) <= 3));

    // No text at all, and so no bullet.
    let nothing = format!(
        r#"<a:p><a:pPr marL="0"><a:buChar char="•"/></a:pPr>{high}<a:endParaRPr sz="4000"/></a:p><a:p>{a}</a:p>"#
    );
    let pixels = drawn_with(&nothing);
    assert!(third(&pixels) == its);
    assert!(pixels[..190 * 960].iter().all(|pixel| *pixel == pixels[0]));

    // A bullet is as what is first in its paragraph is.
    let green = r#"<a:br><a:rPr sz="4000"><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></a:rPr></a:br>"#;
    let pixels = paragraph(&[r#"<a:pPr><a:buChar char="■"/></a:pPr>"#, green, a]);
    let is_green = |pixel: &[u8; 4]| pixel[1] > 200 && pixel[0].max(pixel[2]) < 60;
    assert!(pixels.iter().any(is_green));
}

// python-pptx leaves a text without its language, and an Office in Japanese has Japanese for that of any text.
#[test]
fn a_text_is_drawn_in_a_font_that_has_it_whatever_language_it_is_said_to_be_in() {
    let mut korean = Vec::new();
    let packed = include_bytes!("../../../../vendor/oxml-layout/fonts/NotoSansKR-F266a-subset.ttf.zlib");
    flate2::read::ZlibDecoder::new(&packed[..])
        .read_to_end(&mut korean)
        .unwrap();
    let korean = [office::renamed(&korean, "Malgun Gothic", false)];
    let has_korean = |language: &str, text: &str| {
        let parts = slide_of(&format!("<a:r><a:rPr{language}/><a:t>{text}</a:t></a:r>"));
        on_machine(&korean, |machine| {
            fonts(&parts, &Pictures::default(), &machine)
                .iter()
                .any(|(name, _)| name == "Malgun Gothic")
        })
    };
    for language in ["", r#" lang="ja-JP""#] {
        assert!(has_korean(language, "안녕하세요"), "{language}");
        assert!(!has_korean(language, "こんにちは、世界 Hello"), "{language}");
    }
}

// 「游ゴシック Light」 is a font of its own for Office, and one of 「游ゴシック」 for what knows of more weights than two.
#[test]
fn a_font_is_found_by_the_name_office_has_for_it() {
    let [font, _] = office::own_font(LAST_RESORT);
    let names = [(1, "Test Light"), (6, "Test-Light"), (16, "Test"), (17, "Light")];
    let light = office::with_names(&font, &names);
    let deck = deck_after(|package| {
        put(
            package,
            "/ppt/slides/slide2.xml",
            r#"<a:rPr sz="20000"/>"#,
            r#"<a:rPr sz="20000"><a:ea typeface="Test Light"/></a:rPr>"#,
        );
    });
    let fonts = fonts_of(&pdf_on_machine(&[light], deck));
    assert!(fonts.contains("Test"), "{fonts:?}");
}

// As python-pptx leaves a deck of today's Office it adds notes to: these have a theme of their own.
#[test]
fn the_font_of_a_script_is_that_of_the_body_of_the_slides_and_not_of_the_notes() {
    let theme = |title: &str, body: &str| {
        let fonts =
            [title, body].map(|font| format!(r#"<a:ea typeface=""/><a:font script="Jpan" typeface="{font}"/>"#));
        part_of(&fonts.concat())
    };
    let parts = HashMap::from([
        (
            "/ppt/theme/theme1.xml".to_owned(),
            theme("游ゴシック Light", "游ゴシック"),
        ),
        (
            "/ppt/theme/theme2.xml".to_owned(),
            theme("ＭＳ Ｐゴシック", "ＭＳ Ｐゴシック"),
        ),
    ]);
    assert_eq!(Named::by(&parts).of_scripts["Jpan"], "游ゴシック");
}

#[test]
fn a_font_that_cannot_be_put_in_a_pdf_does_not_keep_a_pptx_from_being_shown() {
    // A font without its outlines, whose table is still in the order of the others under this name.
    let [mut spoiled, _] = office::own_font(LAST_RESORT);
    let outlines = spoiled.windows(4).position(|tag| tag == b"glyf").unwrap();
    spoiled[outlines..outlines + 4].copy_from_slice(b"glyx");
    let deck = || Presentation::from_bytes(include_bytes!("../../../../tests/fixtures/slides/deck.pptx")).unwrap();
    // 「」 is what the theme of this file asks for its Japanese.
    assert!(on_its_stack(|| {
        deck()
            .to_pdf_deterministic_with_fonts(&[("", spoiled.as_slice())])
            .is_err()
    }));
    let own = office::own_font(LAST_RESORT).map(|font| (LAST_RESORT.to_owned(), font));
    let fonts: Vec<_> = [(String::new(), spoiled)].into_iter().chain(own).collect();
    let pdf = on_its_stack(|| drawn(deck(), &Pictures::default(), &Texts::default(), &fonts).unwrap());
    assert!(pdf.starts_with(b"%PDF"));
}

/// `font` with an axis for its weight, on which what is drawn in it is at `its`, from `least` to `most`.
fn of_weights(font: &[u8], [least, its, most]: [u32; 3]) -> Vec<u8> {
    // The table comes after the others, which are 16 further on for one more in the list of them.
    let at = (font.len() + 16).next_multiple_of(4);
    let mut axis = [1u16, 0, 16, 2, 1, 20, 0, 8].map(u16::to_be_bytes).concat();
    axis.extend(b"wght");
    axis.extend([least, its, most].map(|weight| (weight << 16).to_be_bytes()).concat());
    axis.extend([0, 0, 1, 0]);
    let tables = &font[12..12 + 16 * usize::from(font[5])];
    let mut list: Vec<Vec<u8>> = (tables.chunks(16))
        .map(|table| {
            let place = u32::from_be_bytes([table[8], table[9], table[10], table[11]]) + 16;
            [&table[..8], &place.to_be_bytes(), &table[12..]].concat()
        })
        .collect();
    let place = [at, axis.len()].map(|number| (number as u32).to_be_bytes()).concat();
    list.push([&b"fvar"[..], &[0; 4], &place].concat());
    // By their names, as they are looked for.
    list.sort();
    let mut of_weights = [&font[..12], &list.concat(), &font[12 + tables.len()..]].concat();
    of_weights[5] += 1;
    of_weights.resize(at, 0);
    of_weights.extend(axis);
    of_weights
}

// The Noto Sans JP of Windows 11 and of Google Fonts is the thinnest where no weight is asked for.
#[test]
fn text_that_is_not_bold_is_drawn_in_the_regular_of_a_font_of_many_weights() {
    let [font, _] = office::own_font(LAST_RESORT);
    let names = |weights: [u32; 3]| -> BTreeSet<String> {
        let font = of_weights(&font, weights);
        let deck = include_bytes!("../../../../tests/fixtures/slides/deck.pptx");
        // 「」 is what the theme of this file asks for its Japanese.
        let pdf = on_its_stack(|| {
            let deck = Presentation::from_bytes(deck).unwrap();
            deck.to_pdf_deterministic_with_fonts(&[("", font.as_slice())]).unwrap()
        });
        fonts_of(&pdf)
    };
    let (own, regular) = ("ArialUnicodeMS", "ArialUnicodeMS-wght400");
    let thin = names([100, 100, 900]);
    assert!(thin.contains(regular) && !thin.contains(own), "{thin:?}");
    // The last is on a scale of its own, as the Skia of macOS, whose regular is 1.
    for weights in [[100, 400, 900], [1, 2, 3]] {
        let names = names(weights);
        assert!(names.contains(own), "{weights:?}: {names:?}");
    }
}

#[test]
fn a_font_is_taken_without_the_others_in_its_file() {
    let mut file = [&b"ttcf"[..], &[0, 1, 0, 0], &[0, 0, 0, 2], &[0; 8]].concat();
    for (index, mut font) in office::own_font(LAST_RESORT).into_iter().enumerate() {
        let from = file.len() as u32;
        file[12 + 4 * index..][..4].copy_from_slice(&from.to_be_bytes());
        // Where each of its tables is, is told from the start of the file.
        for table in 0..usize::from(font[5]) {
            let place = &mut font[20 + 16 * table..][..4];
            let at = from + u32::from_be_bytes([place[0], place[1], place[2], place[3]]);
            place.copy_from_slice(&at.to_be_bytes());
        }
        file.extend(font);
    }
    let weights = |file: Vec<u8>| {
        let mut fonts = fontdb::Database::new();
        fonts.load_font_data(file);
        fonts.faces().map(|face| face.weight).collect::<Vec<_>>()
    };
    let both = weights(file.clone());
    assert_eq!(both.len(), 2);
    assert_ne!(both[0], both[1]);
    for index in [0, 1] {
        assert_eq!(weights(office::alone(file.clone(), index as u32)), [both[index]]);
    }
}

// As some of the themes that PowerPoint comes with, under white text.
#[test]
fn the_picture_that_a_theme_has_behind_its_slides_is_drawn_in_the_colors_of_the_slide() {
    let deck = deck_after(|package| {
        let white = RgbImage::from_pixel(8, 8, Rgb([255; 3]));
        package.set_part("/ppt/media/image1.png", written(&white.into(), ImageFormat::Png));
        let theme = "/ppt/theme/theme1.xml";
        let id = related(package, theme, "image", "/ppt/media/image1.png");
        let picture = format!(
            r#"<a:bgFillStyleLst><a:blipFill dpi="0" rotWithShape="1"><a:blip xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:embed="{id}"><a:duotone><a:schemeClr val="phClr"><a:shade val="20000"/></a:schemeClr><a:schemeClr val="phClr"/></a:duotone></a:blip><a:srcRect/><a:stretch><a:fillRect/></a:stretch></a:blipFill>"#
        );
        let first = r#"<a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
        put(package, theme, first, &picture);
        let master = "/ppt/slideMasters/slideMaster1.xml";
        let style = |color: &str| format!(r#"<p:bgRef idx="1001"><a:schemeClr val="{color}"/>"#);
        put(package, master, &style("bg1"), &style("accent2"));
    });
    let [color] = colors(deck, 1, [(900, 500)]);
    assert!(is_near(color, [0xC0, 0x50, 0x4D]), "{color:?}");
}

#[test]
fn a_shape_that_is_filled_with_a_picture_of_its_theme_has_its_color() {
    let deck = deck_after(|package| {
        let theme = "/ppt/theme/theme1.xml";
        let id = related(package, theme, "image", "/ppt/media/image1.png");
        let picture = format!(
            r#"<a:fillStyleLst><a:blipFill><a:blip xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:embed="{id}"/><a:tile tx="0" ty="0" sx="50000" sy="50000" flip="none" algn="tl"/></a:blipFill>"#
        );
        let first = r#"<a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
        put(package, theme, first, &picture);
        let slide = "/ppt/slides/slide1.xml";
        put(
            package,
            slide,
            r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#,
            "",
        );
        put(package, slide, r#"<a:fillRef idx="3">"#, r#"<a:fillRef idx="1">"#);
    });
    let [color] = colors(deck, 0, [(540, 120)]);
    assert!(is_near(color, [0x4F, 0x81, 0xBD]), "{color:?}");
}

// As the designs that PowerPoint offers have a shape over the whole of a slide.
#[test]
fn a_shape_that_shows_what_is_behind_its_slide_is_filled_with_that() {
    // Red as far as 120 across.
    let picture = RgbImage::from_fn(160, 90, |x, _| Rgb(if x < 20 { [255, 0, 0] } else { [0, 0, 255] }));
    // From 60 to 180 across, over a picture; and with what has the background: the slide, or its master.
    let drawn = |on_slide: Option<&str>, has_style: bool| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide1.xml";
            if !has_style {
                let xml = String::from_utf8(package.get_part(slide).unwrap().to_vec()).unwrap();
                let (before, style) = xml.split_once("<p:style>").unwrap();
                let (_, after) = style.split_once("</p:style>").unwrap();
                package.set_part(slide, [before, after].concat().into_bytes());
            }
            package.set_part(
                "/ppt/media/image9.png",
                written(&picture.clone().into(), ImageFormat::Png),
            );
            package.content_types.add_override("/ppt/media/image9.png", "image/png");
            let shape = r#"<p:sp><p:nvSpPr><p:cNvPr id="3" name="Rectangle 2"/>"#;
            put(
                package,
                slide,
                shape,
                &shape.replace("<p:sp>", r#"<p:sp useBgFill="1">"#),
            );
            put(
                package,
                slide,
                r#"<a:off x="6096000" y="762000"/>"#,
                r#"<a:off x="762000" y="762000"/>"#,
            );
            put(
                package,
                slide,
                r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#,
                "",
            );
            if let Some(its) = on_slide {
                let id = related(package, slide, "image", "/ppt/media/image9.png");
                let its = its.replace("{id}", &id);
                let behind = format!("<p:cSld><p:bg><p:bgPr>{its}<a:effectLst/></p:bgPr></p:bg>");
                put(package, slide, "<p:cSld>", &behind);
            } else {
                let master = "/ppt/slideMasters/slideMaster1.xml";
                let color = |name: &str| format!(r#"<p:bgRef idx="1001"><a:schemeClr val="{name}"/>"#);
                put(package, master, &color("bg1"), &color("accent2"));
            }
        });
        colors(deck, 0, [(100, 120), (150, 120)])
    };
    let green = r#"<a:solidFill><a:srgbClr val="00FF00"/></a:solidFill>"#;
    let picture = r#"<a:blipFill><a:blip r:embed="{id}"/><a:stretch><a:fillRect/></a:stretch></a:blipFill>"#;
    for (on_slide, has_style, expected) in [
        (None, true, [[0xC0, 0x50, 0x4D]; 2]),
        // As one that was in a ppt.
        (None, false, [[0xC0, 0x50, 0x4D]; 2]),
        (Some(green), true, [[0, 255, 0]; 2]),
        (Some(picture), true, [[255, 0, 0], [0, 0, 255]]),
    ] {
        let is = drawn(on_slide, has_style);
        let are_near = is.into_iter().zip(expected).all(|(is, its)| is_near(is, its));
        assert!(are_near, "{on_slide:?} {has_style}: {is:?}");
    }
}

#[test]
fn a_shape_that_has_the_fill_of_its_group_is_filled_with_that() {
    let drawn = |of_group: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide1.xml";
            let shape = r#"<p:sp><p:nvSpPr><p:cNvPr id="3" name="Rectangle 2"/>"#;
            let group = |fill: &str| {
                format!(
                    r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="8" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="12192000" cy="6858000"/><a:chOff x="0" y="0"/><a:chExt cx="12192000" cy="6858000"/></a:xfrm>{fill}</p:grpSpPr>"#
                )
            };
            // One in another, which has none of its own.
            let groups = [group(of_group), group("<a:grpFill/>")].concat();
            put(package, slide, shape, &format!("{groups}{shape}"));
            put(
                package,
                slide,
                "</p:sp><p:graphicFrame>",
                "</p:sp></p:grpSp></p:grpSp><p:graphicFrame>",
            );
            let blue = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#;
            put(package, slide, blue, "<a:grpFill/>");
        });
        let [color] = colors(deck, 0, [(540, 120)]);
        color
    };
    let green = drawn(r#"<a:solidFill><a:srgbClr val="00FF00"/></a:solidFill>"#);
    assert!(is_near(green, [0, 255, 0]), "{green:?}");
    let none = drawn("");
    assert!(is_near(none, [255; 3]), "{none:?}");
}

#[test]
fn a_text_has_the_looks_that_its_layout_has_in_its_place() {
    let looks = |fill: &str, line: &str| {
        format!(
            r#"<a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="{fill}"/></a:solidFill><a:ln w="127000"><a:solidFill><a:srgbClr val="{line}"/></a:solidFill></a:ln>"#
        )
    };
    // At the corner of the ellipse, in it, and on its line.
    let drawn = |own: &str| {
        let deck = deck_after(|package| {
            in_a_place(package, "", "");
            let of_layout = format!("<p:spPr>{}</p:spPr>", looks("00FF00", "FF0000"));
            put(package, "/ppt/slideLayouts/slideLayout7.xml", "<p:spPr/>", &of_layout);
            let its = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#;
            put(package, "/ppt/slides/slide2.xml", its, own);
        });
        colors(deck, 1, [(110, 110), (250, 125), (396, 250)])
    };
    let near = |is: [[u8; 3]; 3], its: [[u8; 3]; 3]| {
        let mut both = is.into_iter().zip(its);
        assert!(both.all(|(is, its)| is_near(is, its)), "{is:?}");
    };
    near(drawn(""), [[255; 3], [0, 255, 0], [255, 0, 0]]);
    near(drawn("<a:noFill/>"), [[255; 3], [255; 3], [255, 0, 0]]);
    near(
        drawn(&looks("0000FF", "FFFF00")),
        [[255; 3], [0, 0, 255], [255, 255, 0]],
    );
}

// PowerPoint leaves what was in a place that the layout of a slide has no more, by a number that no place has.
#[test]
fn a_text_whose_place_its_layout_does_not_have_is_where_its_master_has_it() {
    let drawn = |properties: &str, of_text: &str, style: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let place = r#"<p:cNvSpPr/><p:nvPr><p:ph type="body" idx="4294967295"/></p:nvPr>"#;
            put(package, slide, r#"<p:cNvSpPr txBox="1"/><p:nvPr/>"#, place);
            let own = r#"<a:xfrm><a:off x="1270000" y="1270000"/><a:ext cx="3810000" cy="3810000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#;
            put(package, slide, own, properties);
            let own =
                r#"<a:bodyPr wrap="none" lIns="0" tIns="0" rIns="0" bIns="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/>"#;
            put(
                package,
                slide,
                own,
                &format!("<a:bodyPr{of_text}/><a:lstStyle>{style}</a:lstStyle>"),
            );

            let master = "/ppt/slideMasters/slideMaster1.xml";
            put(
                package,
                master,
                r#"bIns="45720" rtlCol="0">"#,
                r#"bIns="45720" rtlCol="0" anchor="b">"#,
            );
            let of_place = r#"<a:lstStyle/><a:p><a:pPr lvl="0"/>"#;
            let to_the_right = r#"<a:lstStyle><a:lvl1pPr algn="r"/></a:lstStyle><a:p><a:pPr lvl="0"/>"#;
            put(package, master, of_place, to_the_right);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    // At the right and the bottom of 36 to 684 across and 126 to 482 down.
    let its = drawn("", "", "");
    assert!(has_ink(&its, &(300..482), 480..684) && !has_ink(&its, &(126..180), 0..960));
    let place = r#"<a:xfrm><a:off x="457200" y="1600200"/><a:ext cx="8229600" cy="4525963"/></a:xfrm>"#;
    let of_text = r#" lIns="91440" tIns="45720" rIns="91440" bIns="45720" anchor="b""#;
    assert!(is_as(&its, &drawn(place, of_text, r#"<a:lvl1pPr algn="r"/>"#)));

    // The number of a slide is where its layout has that, whatever the two call its place.
    let place = r#"<a:xfrm><a:off x="1270000" y="1270000"/><a:ext cx="3810000" cy="3810000"/></a:xfrm>"#;
    let drawn = |own: &str| {
        let deck = deck_after(|package| {
            let [slide, layout] = ["/ppt/slides/slide2.xml", "/ppt/slideLayouts/slideLayout7.xml"];
            let number = r#"<p:cNvSpPr/><p:nvPr><p:ph type="sldNum" idx="20"/></p:nvPr>"#;
            put(package, slide, r#"<p:cNvSpPr txBox="1"/><p:nvPr/>"#, number);
            put(package, slide, place, own);
            let of_layout = r#"<p:ph type="sldNum" sz="quarter" idx="12"/></p:nvPr></p:nvSpPr><p:spPr"#;
            put(
                package,
                layout,
                &format!("{of_layout}/>"),
                &format!("{of_layout}>{place}</p:spPr>"),
            );
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let its = drawn("");
    assert!(its.iter().any(|its| *its != [255; 4]) && is_as(&its, &drawn(place)));
}

// A master has a place for the date before that for the number.
#[test]
fn the_number_of_a_slide_does_not_have_the_looks_of_its_date() {
    let deck = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        let place = r#"<p:cNvSpPr/><p:nvPr><p:ph type="sldNum" sz="quarter" idx="12"/></p:nvPr>"#;
        put(package, slide, r#"<p:cNvSpPr txBox="1"/><p:nvPr/>"#, place);
        put(package, slide, "<a:noFill/>", "");
        let of_date = r#"cx="2133600" cy="365125"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" lIns="91440" tIns="45720" rIns="91440" bIns="45720" rtlCol="0" anchor="ctr"/><a:lstStyle><a:lvl1pPr algn="l">"#;
        let red = r#"</a:prstGeom><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></p:spPr>"#;
        let red = of_date.replace("</a:prstGeom></p:spPr>", red);
        put(package, "/ppt/slideMasters/slideMaster1.xml", of_date, &red);
    });
    assert_eq!(colors(deck, 1, [(105, 395)]), [[255; 3]]);
}

#[test]
fn a_shape_has_its_fill_and_its_line_in_the_parts_that_have_them() {
    // Of one from 100 to 400 across and down.
    let drawn = |geometry: &str, fill: &str, line: &str, spots: [(usize, usize); 3]| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let of = |color: &str| match color {
                "" => "<a:noFill/>".to_owned(),
                color => format!(r#"<a:solidFill><a:srgbClr val="{color}"/></a:solidFill>"#),
            };
            let its = format!(r#"{geometry}{}<a:ln w="127000">{}</a:ln>"#, of(fill), of(line));
            let was = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#;
            put(package, slide, was, &its);
            put(package, slide, "日", "");
        });
        colors(deck, 1, spots)
    };
    let of_name = |name: &str| format!(r#"<a:prstGeom prst="{name}"><a:avLst/></a:prstGeom>"#);
    let near = |is: [[u8; 3]; 3], its: [[u8; 3]; 3]| {
        assert!(is.iter().zip(its).all(|(is, its)| is_near(*is, its)), "{is:?}");
    };
    let [white, red, green] = [[255; 3], [255, 0, 0], [0, 255, 0]];

    // Two brackets, with nothing from one to the other but what is in them.
    let spots = [(250, 101), (101, 250), (250, 250)];
    near(drawn(&of_name("bracketPair"), "", "FF0000", spots), [white, red, white]);
    near(
        drawn(&of_name("bracketPair"), "00FF00", "FF0000", spots),
        [green, red, green],
    );
    // The front of a cube, a side and the top.
    let spots = [(200, 300), (380, 250), (250, 140)];
    near(
        drawn(&of_name("cube"), "00FF00", "", spots),
        [green, [0, 204, 0], [51, 255, 51]],
    );

    // All of them have a shadow, here twenty points to the right.
    let shadow = r#"<a:solidFill><a:srgbClr val="00FF00"/></a:solidFill><a:effectLst><a:outerShdw blurRad="0" dist="254000" dir="0"><a:srgbClr val="0000FF"/></a:outerShdw></a:effectLst>"#;
    let deck = with_geometry(&(of_name("cube") + shadow));
    near(
        colors(deck, 1, [(200, 300), (410, 200), (410, 390)]),
        [green, [0, 0, 255], white],
    );

    // One that is drawn in the file: a square without a line, and a line alone along its middle.
    let square = r#"<a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="4" y="0"/></a:lnTo><a:lnTo><a:pt x="4" y="4"/></a:lnTo><a:lnTo><a:pt x="0" y="4"/></a:lnTo><a:close/>"#;
    let corner = r#"<a:moveTo><a:pt x="0" y="2"/></a:moveTo><a:lnTo><a:pt x="2" y="2"/></a:lnTo><a:lnTo><a:pt x="2" y="4"/></a:lnTo>"#;
    let own = format!(
        r#"<a:custGeom><a:avLst/><a:pathLst><a:path w="4" h="4" stroke="0">{square}</a:path><a:path w="4" h="4" fill="none">{corner}</a:path></a:pathLst></a:custGeom>"#
    );
    let spots = [(250, 101), (175, 250), (200, 300)];
    near(drawn(&own, "00FF00", "FF0000", spots), [green, red, green]);

    // Its text is where the first of its parts tells, in whatever the others are measured in.
    let with_text = |size: u32, line: &str| {
        let corner = r#"<a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="0" y="1"/></a:lnTo>"#;
        let its = format!(
            r#"<a:custGeom><a:avLst/><a:rect l="1" t="1" r="4" b="4"/><a:pathLst><a:path w="4" h="4" stroke="0">{square}</a:path><a:path w="{size}" h="{size}" fill="none">{corner}</a:path></a:pathLst></a:custGeom><a:noFill/>{line}"#
        );
        let was = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#;
        let deck = deck_after(|package| put(package, "/ppt/slides/slide2.xml", was, &its));
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let line = r#"<a:ln w="12700"><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></a:ln>"#;
    let its = with_text(4, line);
    assert!(has_ink(&its, &(0..540), 0..960) && is_as(&with_text(400, line), &its));
}

/// The second slide with `geometry` in place of the square of its text, from 100 to 400 across and down, and no text.
fn with_geometry(geometry: &str) -> Vec<u8> {
    deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        let was = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#;
        put(package, slide, was, geometry);
        put(package, slide, "日", "");
    })
}

#[test]
fn the_text_of_a_part_of_a_circle_is_where_that_of_the_whole_is() {
    let drawn = |name: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"prst="rect""#, &format!(r#"prst="{name}""#));
            put(package, slide, r#"wrap="none""#, r#"wrap="square""#);
            put(package, slide, r#"sz="20000""#, r#"sz="10000""#);
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let its = drawn("ellipse");
    assert!(has_ink(&its, &(144..356), 144..356) && is_as(&drawn("pie"), &its));
}

// Some of their lines are parts of a circle that is not as wide as it is high, some of one of no size, and some are bent
// toward one point.
#[test]
fn a_shape_with_bent_lines_is_of_its_form() {
    // Whether the first of `spots` is in it and the other is not.
    let is_of = |form: &str, spots: [(usize, usize); 2]| {
        let fill = r#"<a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#;
        let [its, other] = colors(with_geometry(&format!("{form}{fill}")), 1, spots);
        is_near(its, [255, 0, 0]) && other == [255; 3]
    };
    for (name, spots) in [
        ("cloud", [(352, 120), (104, 104)]),
        ("teardrop", [(112, 272), (104, 104)]),
        ("moon", [(130, 250), (264, 224)]),
        ("circularArrow", [(128, 240), (250, 250)]),
        ("round2SameRect", [(112, 144), (102, 102)]),
    ] {
        let form = format!(r#"<a:prstGeom prst="{name}"><a:avLst/></a:prstGeom>"#);
        assert!(is_of(&form, spots), "{name}");
    }
    let bent = r#"<a:custGeom><a:avLst/><a:pathLst><a:path w="100" h="100"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:quadBezTo><a:pt x="100" y="0"/><a:pt x="100" y="100"/></a:quadBezTo><a:lnTo><a:pt x="0" y="100"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    assert!(is_of(bent, [(300, 190), (385, 115)]));
    // One that tells a number of the same name twice is of the last.
    let told_twice = r#"<a:custGeom><a:avLst><a:gd name="f8" fmla="val 0"/></a:avLst><a:gdLst><a:gd name="f8" fmla="val 100"/></a:gdLst><a:pathLst><a:path w="100" h="100"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="f8" y="f8"/></a:lnTo><a:lnTo><a:pt x="0" y="100"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    assert!(is_of(told_twice, [(150, 300), (350, 200)]));
}

#[test]
fn a_line_ends_as_powerpoint_has_it() {
    let [white, red] = [[255; 3], [255, 0, 0]];
    let line = |width: u32, size: &str| {
        format!(
            r#"<a:ln w="{width}"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill><a:tailEnd type="triangle" w="{size}" len="{size}"/></a:ln>"#
        )
    };

    // One of half a point, from 100 to 400 across at 100 down: its arrow is as large as that of one of two.
    let across = r#"<a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom>"#;
    let across = with_geometry(&format!("{across}{}", line(6_350, "med")));
    let across = changed(&across, |package| {
        put(package, "/ppt/slides/slide2.xml", r#"cy="3810000""#, r#"cy="0""#);
    });
    let [middle, above, below, before] = colors(across, 1, [(250, 100), (395, 98), (395, 101), (388, 98)]);
    assert!(middle != white && before == white, "{middle:?} {before:?}");
    assert!(is_near(above, red) && is_near(below, red), "{above:?} {below:?}");

    // The box of a callout, which goes around, has none. What goes from it does, at 40 across and 437.5 down.
    let callout = r#"<a:prstGeom prst="borderCallout1"><a:avLst><a:gd name="adj4" fmla="val -20000"/></a:avLst></a:prstGeom><a:noFill/>"#;
    let callout = with_geometry(&format!("{callout}{}", line(25_400, "lg")));
    let [corner, end] = colors(callout, 1, [(96, 108), (43, 429)]);
    assert!(corner == white && is_near(end, red), "{corner:?} {end:?}");
}

// Some have one that is told, which PowerPoint does not draw.
#[test]
fn a_line_that_goes_around_corners_has_no_fill() {
    let deck = deck_after(|package| {
        // From 100 to 400 across and down, with its corners at 250 across.
        let line = r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="9" name=""/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr><a:xfrm><a:off x="1270000" y="1270000"/><a:ext cx="3810000" cy="3810000"/></a:xfrm><a:prstGeom prst="bentConnector3"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill><a:ln w="50800"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln></p:spPr></p:cxnSp></p:spTree>"#;
        put(package, "/ppt/slides/slide2.xml", "日", "");
        put(package, "/ppt/slides/slide2.xml", "</p:spTree>", line);
    });
    let [inside, on_it] = colors(deck, 1, [(230, 130), (250, 250)]);
    assert!(
        inside == [255; 3] && is_near(on_it, [255, 0, 0]),
        "{inside:?} {on_it:?}"
    );
}

#[test]
fn the_tip_of_an_arrow_is_not_as_wide_as_its_line() {
    let across = r#"<a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom>"#;
    // From 100 to 400 across at 100 down, and ten points wide.
    let line = |end: &str| {
        let line = format!(
            r#"<a:ln w="127000"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill><a:headEnd type="{end}"/><a:tailEnd type="{end}"/></a:ln>"#
        );
        changed(&with_geometry(&format!("{across}{line}")), |package| {
            put(package, "/ppt/slides/slide2.xml", r#"cy="3810000""#, r#"cy="0""#);
        })
    };
    let [white, red] = [[255; 3], [255, 0, 0]];
    let spots = [(102, 97), (120, 108), (250, 97), (380, 108), (397, 97)];
    let arrow = colors(line("triangle"), 1, spots);
    assert!(arrow[0] == white && arrow[4] == white, "{arrow:?}");
    assert!(arrow[1..4].iter().all(|its| is_near(*its, red)), "{arrow:?}");
    // A round one is around where the line ends.
    let [before, after, out] = colors(line("oval"), 1, [(88, 100), (412, 100), (418, 100)]);
    assert!(
        is_near(before, red) && is_near(after, red) && out == white,
        "{before:?} {after:?} {out:?}"
    );
}

#[test]
fn what_a_path_goes_around_twice_is_a_hole() {
    let square = |near: u32, far: u32| {
        format!(
            r#"<a:moveTo><a:pt x="{near}" y="{near}"/></a:moveTo><a:lnTo><a:pt x="{far}" y="{near}"/></a:lnTo><a:lnTo><a:pt x="{far}" y="{far}"/></a:lnTo><a:lnTo><a:pt x="{near}" y="{far}"/></a:lnTo><a:close/>"#
        )
    };
    let form = format!(
        r#"<a:custGeom><a:avLst/><a:pathLst><a:path w="4" h="4">{}{}</a:path></a:pathLst></a:custGeom>"#,
        square(0, 4),
        square(1, 3)
    );
    let its = form.clone() + r#"<a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#;
    let [side, hole] = colors(with_geometry(&its), 1, [(120, 250), (250, 250)]);
    assert!(is_near(side, [255, 0, 0]) && hole == [255; 3], "{side:?} {hole:?}");
    // Its shadow, twenty points to the right, has one too.
    let shadow = r#"<a:effectLst><a:outerShdw blurRad="0" dist="254000" dir="0"><a:srgbClr val="00FF00"/></a:outerShdw></a:effectLst>"#;
    let [edge, hole] = colors(with_geometry(&(its + shadow)), 1, [(185, 250), (250, 250)]);
    assert!(is_near(edge, [0, 255, 0]) && hole == [255; 3], "{edge:?} {hole:?}");

    // So has a picture that it is filled with, whether or not that can be seen through.
    let red = written(&RgbImage::from_pixel(8, 8, Rgb([255, 0, 0])).into(), ImageFormat::Png);
    for thin in ["", r#"<a:alphaModFix amt="50000"/>"#] {
        let fill = format!(
            r#"<a:blipFill><a:blip r:embed="of-picture">{thin}</a:blip><a:stretch><a:fillRect/></a:stretch></a:blipFill>"#
        );
        let deck = changed(&with_geometry(&(form.clone() + &fill)), |package| {
            let slide = "/ppt/slides/slide2.xml";
            package.set_part("/ppt/media/image1.png", red.clone());
            let id = related(package, slide, "image", "/ppt/media/image1.png");
            put(package, slide, "of-picture", &id);
        });
        let [side, hole] = colors(deck, 1, [(120, 250), (250, 250)]);
        assert!(
            side[0] > 250 && side[1] < 140 && hole == [255; 3],
            "{thin}: {side:?} {hole:?}"
        );
    }

    // Nor are two marks of a chart one path, or two bars: they may be over one another.
    let marked = r#"<c:order val="0"/><c:marker><c:symbol val="circle"/></c:marker>"#;
    let series = series(0, [3, 5, 4]);
    let marked = series.replace(r#"<c:order val="0"/>"#, marked);
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    for plot in [
        format!("<c:lineChart>{marked}{on}</c:lineChart>"),
        format!("<c:barChart>{series}{on}</c:barChart>"),
    ] {
        let drawn = rewritten(&with_chart(&(plot + &axes(1, 2))));
        assert!(forms(&drawn).any(|its| its.matches("<a:path ").count() == 3), "{drawn}");
    }
}

#[test]
fn the_gaps_between_round_dots_are_seen() {
    // Dots of ten points from 100 on, each as far from the next one as it is long.
    let across = r#"<a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom>"#;
    for dashes in [
        r#"<a:prstDash val="sysDot"/>"#,
        // rpptx opens no file with either of these two told as 0.
        r#"<a:custDash><a:ds d="0" sp="200000"/></a:custDash><a:miter lim="0"/>"#,
    ] {
        let line = format!(
            r#"<a:ln w="127000" cap="rnd"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>{dashes}</a:ln>"#
        );
        let dotted = changed(&with_geometry(&format!("{across}{line}")), |package| {
            put(package, "/ppt/slides/slide2.xml", r#"cy="3810000""#, r#"cy="0""#);
        });
        let [dot, gap, next] = colors(dotted, 1, [(120, 100), (130, 100), (140, 100)]);
        assert!(
            is_near(dot, [255, 0, 0]) && is_near(next, [255, 0, 0]),
            "{dashes}: {dot:?} {next:?}"
        );
        assert_eq!(gap, [255; 3], "{dashes}");
    }
}

#[test]
fn a_raised_text_is_smaller() {
    let width = |its: &[[u8; 4]]| (0..960).filter(|x| has_ink(its, &(0..540), *x..x + 1)).count();
    let drawn = |attributes: &str| drawn_with(&format!(r#"<a:p><a:r><a:rPr{attributes}/><a:t>日</a:t></a:r></a:p>"#));
    let plain = width(&drawn(r#" sz="18000""#));
    let raised = drawn(r#" sz="18000" baseline="30000""#);
    assert!((plain * 2 / 3).abs_diff(width(&raised)) <= 2);

    // One above all of its line is no less so: rpptx opens no slide with a text that is further from its line than it is high.
    assert!((plain * 2 / 3).abs_diff(width(&drawn(r#" sz="18000" baseline="80000""#))) <= 2);

    // The same of one that has its size from its shape.
    let of_shape = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        let style = r#"<a:lstStyle><a:lvl1pPr><a:defRPr sz="18000"/></a:lvl1pPr></a:lstStyle>"#;
        put(package, slide, "<a:lstStyle/>", style);
        put(package, slide, r#"<a:rPr sz="20000"/>"#, r#"<a:rPr baseline="30000"/>"#);
    });
    assert!(is_as(&pixels(pdf_on_machine(&[], of_shape), 1), &raised));

    // And of one that has it from its paragraph.
    let of_paragraph =
        r#"<a:p><a:pPr><a:defRPr sz="18000"/></a:pPr><a:r><a:rPr baseline="30000"/><a:t>日</a:t></a:r></a:p>"#;
    assert!(is_as(&drawn_with(of_paragraph), &raised));
}

#[test]
fn a_first_line_does_not_start_left_of_its_place() {
    let drawn = |properties: &str| {
        drawn_with(&format!(
            r#"<a:p>{properties}<a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r></a:p>"#
        ))
    };
    let its = drawn("");
    assert!(has_ink(&its, &(0..540), 100..300));
    assert!(is_as(&drawn(r#"<a:pPr marL="635000" indent="-1905000"/>"#), &its));
    // A bullet is there then, with the text as far from it as that is told to be.
    let after_bullet = |margin: u32| {
        let bullet = r#"<a:buChar char="•"/>"#;
        drawn(&format!(r#"<a:pPr marL="{margin}" indent="-1905000">{bullet}</a:pPr>"#))
    };
    let far = after_bullet(1_905_000);
    assert!(!is_as(&far, &its) && is_as(&after_bullet(635_000), &far));

    // Nor where the one of the two is told by its shape.
    let deck = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        let style = r#"<a:lstStyle><a:lvl1pPr marL="1270000" indent="-1270000"/></a:lstStyle>"#;
        put(package, slide, "<a:lstStyle/>", style);
        put(package, slide, "<a:p>", r#"<a:p><a:pPr marL="0"/>"#);
    });
    assert!(is_as(&pixels(pdf_on_machine(&[], deck), 1), &its));
}

// The titles of a master have a style for the first level alone, most often.
#[test]
fn a_title_of_another_level_starts_where_any_title_does() {
    let drawn = |level: u32| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            let place = r#"<p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr>"#;
            put(package, slide, r#"<p:cNvSpPr txBox="1"/><p:nvPr/>"#, place);
            put(
                package,
                slide,
                "<a:p>",
                &format!(r#"<a:p><a:pPr lvl="{level}" algn="l"/>"#),
            );
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let its = drawn(0);
    assert!(has_ink(&its, &(0..540), 100..300) && is_as(&drawn(2), &its));
}

#[test]
fn a_bullet_has_no_line_of_the_text_after_it() {
    // What is before the text, which is from 300 on.
    let bullet = |attributes: &str| -> Vec<[u8; 4]> {
        let pixels = drawn_with(&format!(
            r#"<a:p><a:pPr marL="2540000" indent="-2540000"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="8000"{attributes}/><a:t>日</a:t></a:r></a:p>"#
        ));
        pixels.chunks(960).flat_map(|row| row[..295].to_vec()).collect()
    };
    let plain = bullet("");
    assert!(plain.iter().any(|pixel| pixel[1] < 128));
    for attributes in [r#" u="sng""#, r#" strike="sngStrike""#] {
        assert!(is_as(&bullet(attributes), &plain), "{attributes}");
    }

    // It is in the color of that text, also where that is in a gradient.
    let has_red = |fill: &str| {
        let pixels = drawn_with(&format!(
            r#"<a:p><a:pPr marL="2540000" indent="-2540000"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="8000" u="sng">{fill}</a:rPr><a:t>日</a:t></a:r></a:p>"#
        ));
        let mut bullet = pixels.chunks(960).flat_map(|row| &row[..295]);
        bullet.any(|[blue, green, red, _]| is_near([*red, *green, *blue], [255, 0, 0]))
    };
    let red = r#"<a:srgbClr val="FF0000"/>"#;
    assert!(has_red(&format!("<a:solidFill>{red}</a:solidFill>")));
    assert!(has_red(&format!(
        r#"<a:gradFill><a:gsLst><a:gs pos="0">{red}</a:gs><a:gs pos="100000">{red}</a:gs></a:gsLst><a:lin ang="0"/></a:gradFill>"#
    )));
    assert!(has_red(&format!(
        "<a:ln><a:solidFill>{red}</a:solidFill></a:ln><a:noFill/>"
    )));
}

#[test]
fn a_text_or_a_cell_in_a_gradient_is_in_the_middle_of_it() {
    let gradient = |from: &str, to: &str| {
        format!(
            r#"<a:gradFill><a:gsLst><a:gs pos="0"><a:srgbClr val="{from}"/></a:gs><a:gs pos="100000"><a:srgbClr val="{to}"/></a:gs></a:gsLst><a:lin ang="0"/></a:gradFill>"#
        )
    };
    let drawn = |fill: &str| {
        drawn_with(&format!(
            r#"<a:p><a:r><a:rPr sz="20000">{fill}</a:rPr><a:t>日</a:t></a:r></a:p>"#
        ))
    };
    let plain = drawn(r#"<a:solidFill><a:srgbClr val="8080FF"/></a:solidFill>"#);
    assert!(is_as(&drawn(&gradient("FFFFFF", "0000FF")), &plain));

    let cell = |fill: &str| {
        let deck = deck_after(|package| {
            let was = r#"<a:tcPr><a:solidFill><a:srgbClr val="00C000"/></a:solidFill></a:tcPr>"#;
            put(
                package,
                "/ppt/slides/slide1.xml",
                was,
                &format!("<a:tcPr>{fill}</a:tcPr>"),
            );
        });
        let [its] = colors(deck, 0, [(170, 310)]);
        its
    };
    let its = cell(&gradient("FF0000", "0000FF"));
    assert!(is_near(its, [128, 0, 128]), "{its:?}");

    // One that ends in nothing is half there in the middle.
    let from = r#"<a:srgbClr val="FF0000"/></a:gs>"#;
    let to = r#"<a:srgbClr val="FF0000"><a:alpha val="0"/></a:srgbClr></a:gs>"#;
    let its = cell(&gradient("FF0000", "FF0000").replacen(from, to, 1));
    let half = cell(r#"<a:solidFill><a:srgbClr val="FF0000"><a:alpha val="50000"/></a:srgbClr></a:solidFill>"#);
    assert!(is_near(its, half) && !is_near(its, [255, 0, 0]), "{its:?} {half:?}");
}

// PowerPoint tells the lines of such a cell in it alone, or some of them in the cells that it goes over. rpptx draws those of
// all of them, and opens no file with one twice in a cell.
#[test]
fn a_cell_that_goes_over_others_has_its_lines_all_around() {
    let told = |sides: &[&str]| {
        let line = |its: &&str| {
            format!(r#"<a:ln{its} w="50800"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln{its}>"#)
        };
        format!("<a:tcPr>{}</a:tcPr>", sides.iter().map(line).collect::<String>())
    };
    let cell = |attributes: &str, properties: &str| {
        format!(r#"<a:tc {attributes}><a:txBody><a:bodyPr/><a:lstStyle/><a:p/></a:txBody>{properties}</a:tc>"#)
    };
    for [first, beside, below, last] in [
        [
            told(&["L", "R", "T", "B"]),
            String::new(),
            "<a:tcPr/>".to_owned(),
            r#"<a:tcPr anchor="ctr"></a:tcPr>"#.to_owned(),
        ],
        [
            told(&["L", "T", "B"]),
            told(&["R", "T"]),
            told(&["L", "B"]),
            told(&["R"]),
        ],
    ] {
        let rows = [
            [
                cell(r#"gridSpan="2" rowSpan="2""#, &first),
                cell(r#"rowSpan="2" hMerge="1""#, &beside),
            ],
            [
                cell(r#"gridSpan="2" vMerge="1""#, &below),
                cell(r#"hMerge="1" vMerge="1""#, &last),
            ],
        ];
        let rows = rows
            .map(|row| format!(r#"<a:tr h="762000">{}</a:tr>"#, row.concat()))
            .concat();
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide1.xml";
            let xml = String::from_utf8(package.get_part(slide).unwrap().to_vec()).unwrap();
            let [from, to] = ["<a:tr ", "</a:tbl>"].map(|its| xml.find(its).unwrap());
            put(package, slide, &xml[from..to], &rows);
        });
        // It is from 60 to 300 across and from 300 to 420 down. The last one is in the middle of it.
        let sides = [
            (100, 300),
            (240, 300),
            (60, 330),
            (60, 400),
            (300, 330),
            (300, 400),
            (100, 420),
            (240, 420),
        ];
        let around = colors(deck.clone(), 0, sides);
        assert!(around.iter().all(|its| is_near(*its, [255, 0, 0])), "{around:?}");
        let [middle] = colors(deck, 0, [(180, 360)]);
        assert!(!is_near(middle, [255, 0, 0]), "{middle:?}");
    }
}

// Keynote tells how wide it is in the cell, and its color in the style alone.
#[test]
fn a_line_of_a_cell_that_tells_no_color_is_that_of_the_style() {
    let deck = deck_after(|package| {
        let style = r#"1C3A}"><a:tblStyle styleId="{4C3C2611-4C71-4FC5-86AE-919BDF0F9419}" styleName=""><a:wholeTbl><a:tcStyle><a:tcBdr><a:insideV><a:ln w="50800"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln></a:insideV></a:tcBdr></a:tcStyle></a:wholeTbl></a:tblStyle></a:tblStyleLst>"#;
        put(package, "/ppt/tableStyles.xml", r#"1C3A}"/>"#, style);
        let slide = "/ppt/slides/slide1.xml";
        let [was, its] = [
            "{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}",
            "{4C3C2611-4C71-4FC5-86AE-919BDF0F9419}",
        ];
        put(package, slide, was, its);
        let lines = r#"<a:tcPr><a:lnL w="12700"><a:miter lim="400000"/></a:lnL><a:lnR w="12700"><a:miter lim="400000"/></a:lnR>"#;
        put(package, slide, "<a:tcPr>", lines);
    });
    // Between the cells of each of its two rows.
    let between = colors(deck, 0, [(180, 310), (180, 410)]);
    assert!(between.iter().all(|its| is_near(*its, [255, 0, 0])), "{between:?}");
}

// PowerPoint has the text of a shape as the deck tells, and that of a table as the master does for all other text. The two
// differ in what pandoc writes.
#[test]
fn the_text_of_a_shape_has_the_style_of_the_deck_and_that_of_a_table_that_of_its_master() {
    let plain = |package: &mut OpcPackage| put(package, "/ppt/slides/slide2.xml", r#"<a:rPr sz="20000"/>"#, "");
    let drawn = |deck: &[u8], page: usize| pixels(pdf_on_machine(&[], deck.to_vec()), page);
    let alike = deck_after(plain);
    let other = changed(&alike, |package| {
        let master = "/ppt/slideMasters/slideMaster1.xml";
        let xml = String::from_utf8(package.get_part(master).unwrap().to_vec()).unwrap();
        let [from, to] = ["<p:otherStyle>", "</p:otherStyle>"].map(|its| xml.find(its).unwrap());
        let its = xml[from..to]
            .replace(r#"algn="l""#, r#"algn="r""#)
            .replace(r#"sz="1800""#, r#"sz="4000""#);
        put(package, master, &xml[from..to], &its);
    });
    assert!(drawn(&other, 1) == drawn(&alike, 1));

    // Its table is as one that tells the same itself.
    let told = changed(&alike, |package| {
        for text in ["品目", "金額", "りんご", "120 円"] {
            let its = format!(r#"<a:pPr algn="r"/><a:r><a:rPr sz="4000"/><a:t>{text}</a:t>"#);
            put(
                package,
                "/ppt/slides/slide1.xml",
                &format!("<a:r><a:t>{text}</a:t>"),
                &its,
            );
        }
    });
    let its = drawn(&other, 0);
    assert!(its == drawn(&told, 0) && its != drawn(&alike, 0));
}

// PptxGenJS writes every table so.
#[test]
fn a_table_that_tells_no_style_has_none() {
    let own = r#"<a:tblPr firstRow="1" bandRow="1"><a:tableStyleId>{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}</a:tableStyleId></a:tblPr>"#;
    // At the ends of its two rows.
    let drawn = |properties: &str| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide1.xml";
            put(package, slide, own, properties);
            let fill = r#"<a:solidFill><a:srgbClr val="00C000"/></a:solidFill>"#;
            put(package, slide, fill, "");
        });
        colors(deck, 0, [(290, 310), (290, 410)])
    };
    assert!(is_near(drawn(own)[0], [79, 129, 189]));
    for properties in ["", r#"<a:tblPr firstRow="1"/>"#, "<a:tblPr><a:noFill/></a:tblPr>"] {
        assert_eq!(drawn(properties), [[255; 3]; 2], "{properties}");
    }
}

// python-pptx leaves a place for a picture so when nothing is put in it.
#[test]
fn a_place_with_nothing_in_it_is_not_drawn() {
    let deck = deck_after(|package| {
        let place = |properties: &str| {
            format!(
                r#"<p:sp><p:nvSpPr><p:cNvPr id="9" name=""/><p:cNvSpPr/><p:nvPr><p:ph type="pic" idx="13"/></p:nvPr></p:nvSpPr><p:spPr>{properties}</p:spPr></p:sp></p:spTree>"#
            )
        };
        put(package, "/ppt/slides/slide2.xml", "</p:spTree>", &place(""));
        let at = r#"<a:xfrm><a:off x="6350000" y="1270000"/><a:ext cx="3810000" cy="3810000"/></a:xfrm>"#;
        put(package, "/ppt/slideLayouts/slideLayout7.xml", "</p:spTree>", &place(at));
    });
    let pixels = pixels(pdf_on_machine(&[], deck), 1);
    let mut right = pixels.chunks(960).flat_map(|row| &row[450..]);
    assert!(right.all(|pixel| *pixel == [255; 4]));
}

#[test]
fn a_picture_with_nothing_in_a_part_of_it_shows_its_own_fill_there() {
    let clear = DynamicImage::from(RgbaImage::new(40, 20));
    let deck = deck_after(|package| {
        package.set_part("/ppt/media/image1.png", written(&clear, ImageFormat::Png));
        let rest = "</p:spPr></p:pic>";
        let was = format!(r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>{rest}"#);
        let its =
            r#"<a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#;
        put(package, "/ppt/slides/slide1.xml", &was, &format!("{its}{rest}"));
    });
    assert_eq!(colors(deck, 0, [(180, 120), (62, 62)]), [[255, 0, 0], [255; 3]]);
}

#[test]
fn a_color_is_drawn_in_whichever_way_it_is_told() {
    let square = |change: &dyn Fn(&mut OpcPackage)| colors(deck_after(change), 0, [(540, 120)])[0];
    for (color, its) in [
        (r#"<a:prstClr val="red"/>"#, [255, 0, 0]),
        (r#"<a:prstClr val="dkGreen"/>"#, [0, 100, 0]),
        (
            r#"<a:prstClr val="lime"><a:lumMod val="50000"/></a:prstClr>"#,
            [0, 128, 0],
        ),
        (r#"<a:hslClr hue="7200000" sat="100000" lum="50000"/>"#, [0, 255, 0]),
        (r#"<a:scrgbClr r="100000" g="0" b="100000"/>"#, [255, 0, 255]),
        (r#"<a:sysClr val="windowText"/>"#, [0; 3]),
    ] {
        let is = square(&|package| put(package, "/ppt/slides/slide1.xml", r#"<a:srgbClr val="0000FF"/>"#, color));
        assert!(is_near(is, its), "{color}: {is:?}");
    }

    // An effect in a color that its shape does not tell, or that is not drawn, keeps none of that from being so.
    let glow = r#"<a:effectLst><a:glow rad="63500"><a:schemeClr val="phClr"/></a:glow><a:outerShdw"#;
    let of_shape = r#"<a:effectRef idx="2"><a:schemeClr val="accent1"/></a:effectRef>"#;
    for (from, to) in [("<a:effectLst><a:outerShdw", glow), (r#"<a:srgbClr val="000000">"#, "")] {
        let is = square(&|package| {
            let slide = "/ppt/slides/slide1.xml";
            put(package, slide, "<a:effectLst/>", "");
            let theme = "/ppt/theme/theme1.xml";
            if to.is_empty() {
                put(package, slide, of_shape, r#"<a:effectRef idx="2"/>"#);
                put(package, theme, from, r#"<a:schemeClr val="phClr">"#);
                put(
                    package,
                    theme,
                    "</a:srgbClr></a:outerShdw>",
                    "</a:schemeClr></a:outerShdw>",
                );
            } else {
                put(package, theme, from, to);
            }
        });
        assert!(is_near(is, [0, 0, 255]), "{is:?}");
    }
}

// ECMA-376 lets a slide leave the color of that out.
#[test]
fn what_is_behind_a_slide_may_be_told_without_a_color() {
    let deck = deck_after(|package| {
        let its = r#"<p:cSld><p:bg><p:bgRef idx="1001"/></p:bg>"#;
        put(package, "/ppt/slides/slide2.xml", "<p:cSld>", its);
    });
    assert_eq!(colors(deck, 1, [(10, 10)]), [[255; 3]]);
}

#[test]
fn a_slide_has_the_colors_that_its_layout_has_for_its_names() {
    let deck = deck_after(|package| {
        let own = r#"<a:overrideClrMapping bg1="dk1" tx1="lt1" bg2="dk2" tx2="lt2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>"#;
        let layout = "/ppt/slideLayouts/slideLayout7.xml";
        put(package, layout, "<a:masterClrMapping/>", own);
    });
    let pixels = pixels(pdf_on_machine(&[], deck), 1);
    assert_eq!(pixels[0], [0, 0, 0, 255]);
    assert!(pixels.contains(&[255; 4]));
}

/// The deck with all that is behind the slide `at` in blue.
fn on_blue(deck: &[u8], at: usize) -> Vec<u8> {
    let behind =
        r#"<p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val="0000FF"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>"#;
    changed(deck, |package| {
        put(package, &format!("/ppt/slides/slide{at}.xml"), "<p:cSld>", behind);
    })
}

#[test]
fn what_is_behind_a_gradient_is_seen_through_it() {
    let stop = |at: u32, alpha: u32| {
        format!(r#"<a:gs pos="{at}"><a:srgbClr val="FF0000"><a:alpha val="{alpha}"/></a:srgbClr></a:gs>"#)
    };
    let stops = [stop(0, 100_000), stop(50_000, 50_000), stop(100_000, 0)].concat();
    let gradient = |way: u32| format!(r#"<a:gradFill><a:gsLst>{stops}</a:gsLst><a:lin ang="{way}"/></a:gradFill>"#);
    let blue = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#;
    let square = |way: u32| deck_after(|package| put(package, "/ppt/slides/slide1.xml", blue, &gradient(way)));
    // A line from 100 to 400 across at 100 down.
    let line = format!(
        r#"<a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom><a:ln w="127000">{}</a:ln>"#,
        gradient(0)
    );
    let line = changed(&with_geometry(&line), |package| {
        put(package, "/ppt/slides/slide2.xml", r#"cy="3810000""#, r#"cy="0""#);
    });
    for (deck, slide, spots) in [
        (square(0), 1, [(483, 120), (540, 120), (597, 120)]),
        (square(2_700_000), 1, [(483, 63), (560, 100), (597, 177)]),
        (line, 2, [(107, 103), (250, 97), (393, 100)]),
    ] {
        let [from, middle, to] = colors(on_blue(&deck, slide), slide - 1, spots);
        assert!(from[0] > 235 && from[2] < 20, "{from:?}");
        assert!(middle[0].abs_diff(127) < 8 && middle[2].abs_diff(127) < 8, "{middle:?}");
        assert!(to[0] < 20 && to[2] > 235, "{to:?}");
        assert!([from, middle, to].iter().all(|its| its[1] < 4), "white is in it");
    }
}

#[test]
fn nothing_is_seen_between_the_squares_that_a_fill_is_made_of() {
    let slide = "/ppt/slides/slide1.xml";
    let blue = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#;
    let pattern = |other: &str| {
        format!(
            r#"<a:pattFill prst="lgCheck"><a:fgClr><a:srgbClr val="FF0000"/></a:fgClr><a:bgClr><a:srgbClr val="{other}"/></a:bgClr></a:pattFill>"#
        )
    };
    let stops = [0, 100_000].map(|at| format!(r#"<a:gs pos="{at}"><a:srgbClr val="FF0000"/></a:gs>"#));
    let round = format!(
        r#"<a:gradFill><a:gsLst>{}</a:gsLst><a:path path="circle"><a:fillToRect l="50000" t="50000" r="50000" b="50000"/></a:path></a:gradFill>"#,
        stops.concat()
    );
    // The square, from 480 to 600 across and from 60 to 180 down.
    let square = |deck: Vec<u8>| -> Vec<[u8; 3]> {
        let pixels = pixels(pdf_on_machine(&[], deck), 0);
        let rows = pixels.chunks(960).skip(62).take(116);
        rows.flat_map(|row| row[482..598].iter().map(|[blue, green, red, _]| [*red, *green, *blue]))
            .collect()
    };
    for fill in [&round, &pattern("FF0000")] {
        let of_shape = deck_after(|package| put(package, slide, blue, fill));
        let behind = deck_after(|package| {
            let behind = format!("<p:cSld><p:bg><p:bgPr>{fill}<a:effectLst/></p:bgPr></p:bg>");
            put(package, slide, "<p:cSld>", &behind);
            put(package, slide, blue, "<a:noFill/>");
        });
        for deck in [of_shape, behind] {
            assert!(square(deck).iter().all(|its| is_near(*its, [255, 0, 0])), "{fill}");
        }
    }
    // Both colors of a pattern are there.
    let both = square(deck_after(|package| put(package, slide, blue, &pattern("0000FF"))));
    assert!(both.iter().any(|its| its[0] > 200) && both.iter().any(|its| its[2] > 200));
}

#[test]
fn a_shadow_is_under_its_shape_and_its_picture() {
    let [white, green, blue] = [[255; 3], [0, 255, 0], [0, 0, 255]];
    let deck = |blur: u32, turned: &str| {
        // Twenty points to the right of a square from 480 to 600 across, and of a picture from 60 to 300, both from 60 to
        // 180 down.
        let shadow = format!(
            r#"<a:effectLst><a:outerShdw blurRad="{blur}" dist="254000" dir="0" rotWithShape="0"><a:srgbClr val="00FF00"/></a:outerShdw></a:effectLst>"#
        );
        deck_after(|package| {
            let slide = "/ppt/slides/slide1.xml";
            put(package, slide, "<a:effectLst/>", &shadow);
            put(
                package,
                slide,
                "</a:prstGeom></p:spPr></p:pic>",
                &format!("</a:prstGeom>{shadow}</p:spPr></p:pic>"),
            );
            let place = r#"<a:xfrm><a:off x="6096000" y="762000"/>"#;
            put(package, slide, place, &place.replace("xfrm", &format!("xfrm{turned}")));
        })
    };
    for turned in ["", r#" rot="5400000""#, r#" flipH="1""#] {
        let spots = [(590, 120), (615, 120), (625, 120), (540, 190), (315, 120), (325, 120)];
        let its = colors(deck(0, turned), 0, spots);
        assert_eq!(its, [blue, green, white, white, green, white], "{turned}");

        // Out of sight from ten points in it to ten out of it.
        let [inside, edge, outside] = colors(deck(127_000, turned), 0, [(605, 120), (620, 120), (636, 120)]);
        assert!(
            is_near(inside, green) && outside == white,
            "{turned} {inside:?} {outside:?}"
        );
        assert!(edge[1] > 250 && (90..165).contains(&edge[0]), "{turned} {edge:?}");
    }
}

// PowerPoint writes all of these with a gradient that is chosen from its list.
#[test]
fn a_gradient_is_drawn_whichever_way_it_goes() {
    for (attributes, way, [red, blue]) in [
        (
            r#" flip="none" rotWithShape="0""#,
            r#"<a:lin ang="0" scaled="1"/><a:tileRect/>"#,
            [(485, 120), (595, 120)],
        ),
        (
            r#" flip="none" rotWithShape="1""#,
            r#"<a:path path="circle"><a:fillToRect l="100000" t="100000"/></a:path><a:tileRect r="-100000" b="-100000"/>"#,
            [(595, 175), (485, 65)],
        ),
        // As Google writes it.
        (
            "",
            r#"<a:path path="circle"><a:fillToRect l="100%" t="100%"/></a:path><a:tileRect/>"#,
            [(595, 175), (485, 65)],
        ),
        (
            "",
            r#"<a:path path="rect"><a:fillToRect l="50000" t="50000" r="50000" b="50000"/></a:path>"#,
            [(540, 120), (483, 63)],
        ),
    ] {
        let deck = deck_after(|package| {
            let stop = |at: u32, color: &str| format!(r#"<a:gs pos="{at}"><a:srgbClr val="{color}"/></a:gs>"#);
            let [from, to] = [stop(0, "FF0000"), stop(100_000, "0000FF")];
            let gradient = format!("<a:gradFill{attributes}><a:gsLst>{from}{to}</a:gsLst>{way}</a:gradFill>");
            let blue = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#;
            put(package, "/ppt/slides/slide1.xml", blue, &gradient);
        });
        let is = colors(deck, 0, [red, blue]);
        assert!(is[0][0] > 170 && is[0][2] < 85, "{way}: {is:?}");
        assert!(is[1][0] < 85 && is[1][2] > 170, "{way}: {is:?}");
    }
}

// As a slide is made of two colors with nothing between them.
#[test]
fn a_gradient_that_changes_at_once_is_of_both_of_its_colors() {
    let (red, blue) = ([255, 0, 0], [0, 0, 255]);
    let first = "FF0000";
    let last = "0000FF";
    for (stops, colored) in [
        (
            vec![(0, first), (50_000, first), (50_000, last), (100_000, last)],
            [red, red, blue, blue],
        ),
        (vec![(30_000, first), (30_000, last)], [red, red, blue, blue]),
        (vec![(100_000, first), (100_000, last)], [red; 4]),
    ] {
        let told = stops.iter();
        let told = told.map(|(at, color)| format!(r#"<a:gs pos="{at}"><a:srgbClr val="{color}"/></a:gs>"#));
        let told: String = told.collect();
        let gradient = format!(r#"<a:gradFill><a:gsLst>{told}</a:gsLst><a:lin ang="0"/></a:gradFill>"#);
        let deck = deck_after(|package| {
            let blue = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#;
            put(package, "/ppt/slides/slide1.xml", blue, &gradient);
        });
        let is = colors(deck, 0, [(485, 120), (505, 120), (555, 120), (595, 120)]);
        assert!(
            is.iter().zip(colored).all(|(is, its)| is_near(*is, its)),
            "{stops:?}: {is:?}"
        );
    }
}

// It is as wide outside its shape as in it, and its gradient ends where that does.
#[test]
fn a_line_is_not_in_a_color_that_its_gradient_has_at_the_very_end_alone() {
    for (at, color) in [(100_000, [255, 0, 0]), (0, [0, 255, 0])] {
        let stop = |color: &str| format!(r#"<a:gs pos="{at}"><a:srgbClr val="{color}"/></a:gs>"#);
        let stops = ["FF0000", "00FF00"].map(stop).concat();
        let line = format!(
            r#"<a:noFill/><a:ln w="254000"><a:gradFill><a:gsLst>{stops}</a:gsLst><a:lin ang="0"/></a:gradFill></a:ln>"#
        );
        let deck = deck_after(|package| {
            let its = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill><a:ln><a:noFill/></a:ln>"#;
            put(package, "/ppt/slides/slide1.xml", its, &line);
        });
        let is = colors(deck, 0, [(475, 120), (485, 120), (595, 120), (605, 120)]);
        assert!(is.iter().all(|its| is_near(*its, color)), "{at}: {is:?}");
    }
}

// As the band on the first slide of some of the designs of PowerPoint 2007 is made: rpptx has the pattern alone.
#[test]
fn a_faint_picture_that_has_a_color_over_it_is_in_that_color() {
    let deck = deck_after(|package| {
        let slide = "/ppt/slides/slide1.xml";
        let id = related(package, slide, "image", "/ppt/media/image1.png");
        let picture = format!(
            r#"<a:blipFill><a:blip r:embed="{id}"><a:alphaModFix amt="50000"/></a:blip><a:stretch><a:fillRect/></a:stretch></a:blipFill><a:ln><a:noFill/></a:ln><a:effectLst><a:fillOverlay blend="mult"><a:solidFill><a:srgbClr val="008000"/></a:solidFill></a:fillOverlay></a:effectLst>"#
        );
        let blue = r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill><a:ln><a:noFill/></a:ln><a:effectLst/>"#;
        put(package, slide, blue, &picture);
    });
    let [color] = colors(deck, 0, [(540, 120)]);
    assert!(is_near(color, [0, 0x80, 0]), "{color:?}");
}

// As a pattern behind a slide: rpptx draws no slide at all of a deck with more of them than it has room for.
#[test]
fn a_small_picture_is_laid_side_by_side_over_a_whole_slide() {
    // 9 points across, red on its left and blue on its right.
    let halves = RgbImage::from_fn(12, 12, |x, _| Rgb(if x < 6 { [255, 0, 0] } else { [0, 0, 255] }));
    let deck = deck_after(|package| {
        package.set_part("/ppt/media/image1.png", written(&halves.into(), ImageFormat::Png));
        let slide = "/ppt/slides/slide3.xml";
        let id = related(package, slide, "image", "/ppt/media/image1.png");
        let behind = format!(
            r#"<p:cSld><p:bg><p:bgPr><a:blipFill><a:blip r:embed="{id}"/><a:srcRect/><a:tile tx="0" ty="0" sx="100000" sy="100000" flip="none" algn="tl"/></a:blipFill><a:effectLst/></p:bgPr></p:bg>"#
        );
        put(package, slide, "<p:cSld>", &behind);
    });
    let is = colors(deck, 2, [(2, 10), (6, 10), (911, 530), (915, 530)]);
    assert_eq!(
        is.map(|[red, _, blue]| blue > red),
        [false, true, false, true],
        "{is:?}"
    );
}

// One behind a slide of another shape is, most often, larger than the slide; and one that is whole in a place of another
// shape has nothing beside it.
#[test]
fn a_picture_that_is_not_of_the_shape_of_its_place_is_as_wide_as_it_is_high() {
    // Red but for its middle, on each side.
    let picture = RgbImage::from_fn(80, 80, |x, y| {
        let is_in = (15..65).contains(&x) && (15..65).contains(&y);
        Rgb(if is_in { [0, 0, 255] } else { [255, 0, 0] })
    });
    let with = |its: &str| {
        deck_after(|package| {
            package.set_part(
                "/ppt/media/image1.png",
                written(&picture.clone().into(), ImageFormat::Png),
            );
            let from = "<a:stretch><a:fillRect/></a:stretch>";
            put(package, "/ppt/slides/slide1.xml", from, its);
        })
    };
    let [blue, red] = [[0, 0, 255], [255, 0, 0]];
    for (its, expected) in [
        // As wide as its place, which is half as high: it goes on above and below that.
        (
            r#"<a:stretch><a:fillRect t="-50000" b="-50000"/></a:stretch>"#,
            [red, blue, blue, blue],
        ),
        // As high as its place, in the middle of it.
        (
            r#"<a:srcRect l="-50000" r="-50000"/><a:stretch><a:fillRect/></a:stretch>"#,
            [[255; 3], red, red, blue],
        ),
        // Nothing would be left of it.
        (
            r#"<a:srcRect l="60000" r="40000"/><a:stretch><a:fillRect/></a:stretch>"#,
            [red, red, blue, blue],
        ),
    ] {
        // At its left, at its top, between its left and its middle, and there.
        let is = colors(with(its), 0, [(66, 120), (180, 64), (128, 120), (180, 120)]);
        let are_near = is.into_iter().zip(expected).all(|(is, its)| is_near(is, its));
        assert!(are_near, "{its}: {is:?}");
    }
}

// rpptx opens no file with a number of more than 32 bits in it.
#[test]
fn a_picture_laid_side_by_side_that_is_miles_wide_is_drawn() {
    // A pixel of it is an inch: 72,000 points across.
    let mut wide = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut wide);
    encoder.set_pixel_density(image::codecs::jpeg::PixelDensity::dpi(1));
    let pink = RgbImage::from_pixel(1000, 1000, Rgb([255, 0, 255]));
    encoder.encode_image(&pink).unwrap();
    let deck = deck_after(|package| {
        package.set_part("/ppt/media/image1.jpg", wide);
        package
            .content_types
            .add_override("/ppt/media/image1.jpg", "image/jpeg");
        let slide = "/ppt/slides/slide2.xml";
        let id = related(package, slide, "image", "/ppt/media/image1.jpg");
        let behind = format!(
            r#"<p:cSld><p:bg><p:bgPr><a:blipFill><a:blip r:embed="{id}"/><a:tile tx="0" ty="0" sx="100000" sy="100000" flip="none" algn="tl"/></a:blipFill><a:effectLst/></p:bgPr></p:bg>"#
        );
        put(package, slide, "<p:cSld>", &behind);
        Pictures::taken_from(package);
    });
    assert!(on_its_stack(|| Presentation::from_bytes(&deck).is_ok()));
}

#[test]
fn a_picture_laid_side_by_side_over_more_than_a_slide_is_drawn() {
    // 48 points across.
    let pink = RgbImage::from_pixel(64, 64, Rgb([255, 0, 255]));
    let deck = deck_after(|package| {
        package.set_part("/ppt/media/image1.png", written(&pink.into(), ImageFormat::Png));
        let slide = "/ppt/slides/slide3.xml";
        let id = related(package, slide, "image", "/ppt/media/image1.png");
        let shape = format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="9" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="57150000" cy="31750000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:blipFill><a:blip r:embed="{id}"/><a:tile tx="0" ty="0" sx="100000" sy="100000" flip="none" algn="tl"/></a:blipFill></p:spPr></p:sp></p:spTree>"#
        );
        put(package, slide, "</p:spTree>", &shape);
    });
    let [color] = colors(deck, 2, [(100, 100)]);
    assert!(is_near(color, [255, 0, 255]), "{color:?}");
}

#[test]
fn a_picture_is_in_the_colors_that_powerpoint_gives_it() {
    let color = |changes: &str| {
        let pink = RgbImage::from_pixel(40, 20, Rgb([255, 0, 255]));
        let deck = deck_after(|package| {
            package.set_part("/ppt/media/image1.png", written(&pink.into(), ImageFormat::Png));
            let blip = format!(r#"<a:blip r:embed="rId2">{changes}</a:blip>"#);
            put(package, "/ppt/slides/slide1.xml", r#"<a:blip r:embed="rId2"/>"#, &blip);
        });
        let [color] = colors(deck, 0, [(180, 120)]);
        color
    };
    let pink = r#"<a:srgbClr val="FF00FF"/>"#;
    let clear = r#"<a:srgbClr val="FF00FF"><a:alpha val="0"/></a:srgbClr>"#;
    for (changes, its) in [
        ("<a:grayscl/>", [105; 3]),
        (r#"<a:biLevel thresh="25000"/>"#, [255; 3]),
        (r#"<a:lum bright="70000" contrast="-70000"/>"#, [255, 217, 255]),
        // What the slide has behind it is seen through it.
        (
            format!("<a:clrChange><a:clrFrom>{pink}</a:clrFrom><a:clrTo>{clear}</a:clrTo></a:clrChange>").as_str(),
            [255; 3],
        ),
    ] {
        let color = color(changes);
        assert!(is_near(color, its), "{changes}: {color:?}");
    }
}

/// The pixels of the second slide with `paragraph` as the text in it.
fn drawn_with(paragraph: &str) -> Vec<[u8; 4]> {
    let deck = deck_after(|package| {
        let text = r#"<a:p><a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r></a:p>"#;
        put(package, "/ppt/slides/slide2.xml", text, paragraph);
    });
    pixels(pdf_on_machine(&[], deck), 1)
}

// As the address of a page, or a path. One that is wider by a little may be so for its font alone.
#[test]
fn a_word_that_is_wider_than_its_shape_goes_on_in_the_next_line() {
    // Of letters of 28.6 points each, from 100 to 400 across, in lines of 48.8.
    let drawn = |letters: usize| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide2.xml";
            put(package, slide, r#"wrap="none""#, r#"wrap="square""#);
            put(package, slide, r#"sz="20000""#, r#"lang="en-US" sz="4000""#);
            put(package, slide, "日", &"w".repeat(letters));
        });
        pixels(pdf_on_machine(&[], deck), 1)
    };
    let long = drawn(24);
    for (line, across) in [(105..145, 300..380), (155..190, 300..380), (205..240, 100..200)] {
        assert!(has_ink(&long, &line, across), "{line:?}");
    }
    assert!(!has_ink(&long, &(0..540), 402..960) && !has_ink(&long, &(205..240), 230..400));
    let little = drawn(11);
    assert!(has_ink(&little, &(105..145), 402..420) && !has_ink(&little, &(155..540), 0..960));
}

/// A run for each of `parts`, which has its text and what it looks as.
fn in_looks<const N: usize>(parts: [(&str, &str); N]) -> String {
    parts
        .map(|(text, look)| format!(r#"<a:r><a:rPr sz="6000" {look}/><a:t>{text}</a:t></a:r>"#))
        .concat()
}

// As what is copied from an equation has, whose letters few fonts have.
#[test]
fn a_letter_of_mathematics_is_drawn_as_the_plain_one_in_its_look() {
    let drawn = |runs: &str| drawn_with(&format!("<a:p>{runs}</a:p>"));
    let its = drawn(&in_looks([("且ℎ𝑥\u{302} 𝐀𝟐𝜶𝝐ℕ", r#"u="sng""#)]));
    let written = in_looks([
        ("且", r#"u="sng""#),
        ("hx\u{302}", r#"u="sng" i="1""#),
        (" ", r#"u="sng""#),
        ("A2", r#"u="sng" b="1""#),
        ("αϵ", r#"u="sng" b="1" i="1""#),
        ("ℕ", r#"u="sng""#),
    ]);
    assert!(is_as(&its, &drawn(&written)));
}

// PowerPoint keeps an equation in what rpptx leaves out, and in letters that are slanted on their own.
#[test]
fn an_equation_is_drawn_on_the_line_that_it_is_on() {
    const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
    const A14: &str = "http://schemas.microsoft.com/office/drawing/2010/main";
    const M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
    let said = |its: &str| {
        format!(r#"<m:r><m:rPr/><a:rPr sz="6000"><a:latin typeface="Cambria Math"/></a:rPr><m:t>{its}</m:t></m:r>"#)
    };
    let fraction = |of: &str, by: &str| {
        format!(
            "<m:f><m:fPr><m:ctrlPr/></m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f>",
            said(of),
            said(by)
        )
    };
    let raised = format!("<m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>", said("𝑦"), said("2"));
    let its = [
        said("𝑥³="),
        fraction("𝑎", "𝑏+1"),
        said("+2"),
        fraction("1", "2"),
        said("𝑧+"),
        raised,
    ]
    .concat();
    let equation = format!(
        r#"<a14:m xmlns:a14="{A14}"><m:oMathPara xmlns:m="{M}"><m:oMathParaPr><m:jc m:val="left"/></m:oMathParaPr><m:oMath>{its}</m:oMath></m:oMathPara></a14:m>"#
    );
    let start = format!(r#"<mc:AlternateContent xmlns:mc="{MC}"><mc:Choice xmlns:a14="{A14}" Requires="a14">"#);

    let line = in_looks([
        ("x", r#"i="1""#),
        ("³=", ""),
        ("a", r#"i="1""#),
        ("/(", ""),
        ("b", r#"i="1""#),
        ("+1)+2 1/2 ", ""),
        ("z", r#"i="1""#),
        ("+", ""),
        ("y", r#"i="1""#),
        ("2", r#"baseline="30000""#),
    ]);
    let written = drawn_with(&format!(r#"<a:p><a:pPr algn="l"/>{line}</a:p>"#));
    assert!(has_ink(&written, &(0..540), 100..960));
    for (what, paragraph) in [
        ("alone", format!("<a:p>{equation}</a:p>")),
        (
            "one of two",
            format!("<a:p>{start}{equation}</mc:Choice><mc:Fallback/></mc:AlternateContent></a:p>"),
        ),
    ] {
        assert!(is_as(&drawn_with(&paragraph), &written), "{what}");
    }

    // A shape that is for what knows equations alone.
    let deck = deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        put(
            package,
            slide,
            r#"<a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r>"#,
            &equation,
        );
        put(package, slide, "<p:sp>", &format!("{start}<p:sp>"));
        put(package, slide, "</p:sp>", "</p:sp></mc:Choice></mc:AlternateContent>");
    });
    assert!(is_as(&pixels(pdf_on_machine(&[], deck), 1), &written));

    // A table, which is there again without the text of its equations.
    let with_table = |change: &dyn Fn(&str) -> String| {
        let deck = deck_after(|package| {
            let slide = "/ppt/slides/slide1.xml";
            let xml = String::from_utf8(package.get_part(slide).unwrap().to_vec()).unwrap();
            let [from, to] = ["<p:graphicFrame>", "</p:graphicFrame>"].map(|its| xml.find(its).unwrap());
            let table = &xml[from..to + "</p:graphicFrame>".len()];
            put(package, slide, table, &change(table));
        });
        pixels(pdf_on_machine(&[], deck), 0)
    };
    let run = "<a:r><a:t>りんご</a:t></a:r>";
    let equation = format!(
        r#"<a14:m xmlns:a14="{A14}"><m:oMath xmlns:m="{M}">{}</m:oMath></a14:m>"#,
        said("𝑥")
    );
    let of_two = with_table(&|table| {
        let [choice, other] = [&equation[..], ""].map(|its| table.replace(run, its));
        format!("{start}{choice}</mc:Choice><mc:Fallback>{other}</mc:Fallback></mc:AlternateContent>")
    });
    let its = with_table(&|table| table.replace(run, &in_looks([("x", r#"i="1""#)])));
    assert!(is_as(&of_two, &its) && !is_as(&of_two, &with_table(&|table| table.replace(run, ""))));
}

// The fonts of symbols are on Windows alone, and rpptx draws a letter of one as that letter.
#[test]
fn a_symbol_and_a_number_before_a_text_are_what_powerpoint_draws() {
    let with_bullet = |bullet: &str| {
        drawn_with(&format!(
            r#"<a:p><a:pPr marL="2540000" indent="-2540000">{bullet}</a:pPr><a:r><a:rPr sz="20000"/><a:t>日</a:t></a:r></a:p>"#
        ))
    };
    let own = |bullet: char| {
        with_bullet(&format!(
            r#"<a:buFont typeface="{LAST_RESORT}"/><a:buChar char="{bullet}"/>"#
        ))
    };
    assert!(own('✓') != own('②'));
    for name in ["Wingdings", "wingdings"] {
        let tick = with_bullet(&format!(r#"<a:buFont typeface="{name}"/><a:buChar char="ü"/>"#));
        assert!(tick == own('✓'), "{name}");
    }
    let number = r#"<a:buAutoNum type="circleNumDbPlain" startAt="2"/>"#;
    assert!(with_bullet(&format!(r#"<a:buFont typeface="{LAST_RESORT}"/>{number}"#)) == own('②'));
}

// As PowerPoint leaves an arrow that is typed as 「-->」.
#[test]
fn a_symbol_in_a_text_is_what_powerpoint_draws() {
    let run = |font: &str, text: char| {
        drawn_with(&format!(
            r#"<a:p><a:r><a:rPr sz="20000"><a:sym typeface="{font}"/></a:rPr><a:t>{text}</a:t></a:r></a:p>"#
        ))
    };
    assert!(run("Wingdings", '\u{F0E0}') == run(LAST_RESORT, '→'));
}

/// `deck` as PowerPoint saves it as 「Strict Open XML」: as any other, but for the names of everything in it, and for how
/// a percentage is told.
fn strict(deck: &[u8]) -> Vec<u8> {
    let strict = |text: &str| {
        let mut text = text.to_owned();
        for kind in ["presentationml", "drawingml", "officeDocument"] {
            let its = format!("http://schemas.openxmlformats.org/{kind}/2006/");
            text = text.replace(&its, &format!("http://purl.oclc.org/ooxml/{kind}/"));
        }
        text.replace("extended-properties", "extendedProperties")
            .replace("custom-properties", "customProperties")
            .replace(r#"<c:gapWidth val="50"/>"#, r#"<c:gapWidth val="50%"/>"#)
    };
    changed(deck, |package| {
        let relationships = package.part_rels.values_mut().chain([&mut package.package_rels]);
        for its in relationships.flat_map(|its| &mut its.items) {
            its.rel_type = strict(&its.rel_type);
        }
        let parts: Vec<String> = package
            .parts
            .keys()
            .filter(|part| part.ends_with(".xml"))
            .cloned()
            .collect();
        for part in parts {
            let xml = String::from_utf8(package.get_part(&part).unwrap().to_vec()).unwrap();
            package.set_part(&part, strict(&xml).into_bytes());
        }
    })
}

/// Adds to `package` what an organization keeps with its files, as `its`.
fn add_properties(package: &mut OpcPackage, its: &str) {
    let part = "/docProps/custom.xml";
    package.set_part(part, its.as_bytes().to_vec());
    let kind = "officedocument.custom-properties";
    let kind = format!("application/vnd.openxmlformats-{kind}+xml");
    package.content_types.add_override(part, &kind);
    let kind = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties";
    package.package_rels.add(kind, "docProps/custom.xml");
}

#[test]
fn a_deck_saved_as_strict_open_xml_is_opened() {
    let deck = deck_after(|package| {
        let its = r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="2" name="Label"><vt:lpwstr>1</vt:lpwstr></property></Properties>"#;
        add_properties(package, its);
    });
    let on = r#"<c:gapWidth val="50"/><c:axId val="1"/><c:axId val="2"/>"#;
    let bars = format!(
        r#"<c:barChart><c:barDir val="col"/>{}{on}</c:barChart>{}"#,
        series(0, [3, 5, 4]),
        axes(1, 2)
    );
    for (deck, slide) in [(deck, 0), (with_chart(&bars), 1)] {
        let [is, its] = [strict(&deck), deck].map(|deck| pixels(pdf_on_machine(&[], deck), slide));
        assert!(is == its, "slide {slide}");
    }
}

// rpptx reads all that the file tells of itself before it opens it, none of which is drawn.
#[test]
fn a_deck_with_properties_that_cannot_be_read_is_opened() {
    let deck = deck_after(|package| add_properties(package, "<Properties/>"));
    pdf_on_machine(&[], deck);
}

// rpptx opens no file with any of these, each of which is in files that PowerPoint opens.
#[test]
fn a_deck_with_what_rpptx_does_not_take_is_opened() {
    let [slide, layout, master, styles] = [
        "slides/slide1",
        "slideLayouts/slideLayout7",
        "slideMasters/slideMaster1",
        "tableStyles",
    ]
    .map(|its| format!("/ppt/{its}.xml"));
    let timing = |its: &str| format!("<p:timing><p:tnLst><p:par>{its}</p:par></p:tnLst></p:timing>");
    // As Google has it on a slide with anything that moves.
    let of_google = timing(r#"<p:cTn dur="indefinite" nodeType="tmRoot" restart="never"/>"#);
    // One that goes along a path.
    let of_path = timing(
        r#"<p:cTn id="1" dur="indefinite" nodeType="tmRoot"><p:childTnLst><p:animMotion origin="layout" path="M 0 0 L 0.2 0 E"><p:cBhvr><p:cTn id="2" dur="2000" fill="hold"/><p:tgtEl><p:spTgt spid="5"/></p:tgtEl><p:attrNameLst><p:attrName>ppt_x</p:attrName><p:attrName>ppt_y</p:attrName></p:attrNameLst></p:cBhvr></p:animMotion></p:childTnLst></p:cTn>"#,
    );
    let of_layout = timing(r#"<p:cTn id="1" dur="indefinite" restart="never" nodeType="tmRoot"/>"#);
    let coming = r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main" Requires="p14"><p:transition spd="slow" p14:dur="2000"/></mc:Choice><mc:Fallback><p:transition spd="slow"/></mc:Fallback></mc:AlternateContent>"#;
    let [end, end_of_layout] = ["</p:clrMapOvr></p:sld>", "</p:clrMapOvr></p:sldLayout>"];
    let as_the_table = r#"def="{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}"><a:tblStyle styleId="{5940675A-B579-460E-94D1-54222C63F5DA}" styleName="A"><a:wholeTbl><a:tcTxStyle b="def" i="def"/><a:tcStyle><a:tcBdr/></a:tcStyle></a:wholeTbl></a:tblStyle></a:tblStyleLst>"#;
    let square = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="0000FF"/>"#;
    let corners = [("0", "0"), ("x", "0"), ("x", "x"), ("0", "x")].map(|(x, y)| format!(r#"<a:pt x="{x}" y="{y}"/>"#));
    let [from, to @ ..] = corners;
    let to = to.map(|its| format!("<a:lnTo>{its}</a:lnTo>")).concat();
    let by_formula = format!(
        r#"<a:custGeom><a:avLst/><a:gdLst><a:gd name="x" fmla="+- 100 0 0 7"/></a:gdLst><a:pathLst><a:path w="100" h="100"><a:moveTo>{from}</a:moveTo>{to}<a:close/></a:path></a:pathLst></a:custGeom><a:solidFill><a:srgbClr val="0000FF"/>"#
    );

    let of_text = r#"<a:rPr sz="4000"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#;

    let as_it_is = pixels(pdf_on_machine(&[], deck_after(|_| {})), 0);
    for (part, from, to) in [
        (&slide, end, format!("</p:clrMapOvr>{of_google}</p:sld>")),
        (&slide, end, format!("</p:clrMapOvr>{coming}{of_path}</p:sld>")),
        (
            &layout,
            end_of_layout,
            format!("</p:clrMapOvr>{coming}{of_layout}</p:sldLayout>"),
        ),
        (
            &styles,
            r#"def="{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}"/>"#,
            as_the_table.to_owned(),
        ),
        (&slide, square, by_formula),
        // As PowerPoint for the Mac has written some.
        (
            &slide,
            of_text,
            format!(r#"{of_text}<a:ea typeface=""/><a:cs typeface=""/>"#),
        ),
        (
            &slide,
            r#"<a:p><a:r><a:rPr sz="4000">"#,
            r#"<a:p><a:pPr><a:buFont typeface=""/><a:buChar char=""/></a:pPr><a:r><a:rPr sz="4000">"#.to_owned(),
        ),
    ] {
        let deck = deck_after(|package| put(package, part, from, &to));
        assert!(pixels(pdf_on_machine(&[], deck), 0) == as_it_is, "{to}");
    }
    let deck = deck_after(|package| {
        let xml = String::from_utf8(package.get_part(&master).unwrap().to_vec()).unwrap();
        let [from, to] = ["<p:otherStyle>", "</p:otherStyle>"].map(|its| xml.find(its).unwrap());
        put(package, &master, &xml[from..to + "</p:otherStyle>".len()], "");
    });
    assert!(
        pixels(pdf_on_machine(&[], deck), 0) == as_it_is,
        "a style of the master"
    );
    for in_bytes in [u16::to_le_bytes, u16::to_be_bytes] {
        let deck = deck_after(|package| {
            let xml = String::from_utf8(package.get_part(&slide).unwrap().to_vec()).unwrap();
            let xml = format!("\u{FEFF}{}", xml.replace("UTF-8", "UTF-16"));
            let xml: Vec<u8> = xml.encode_utf16().flat_map(in_bytes).collect();
            package.set_part(&slide, xml);
        });
        assert!(pixels(pdf_on_machine(&[], deck), 0) == as_it_is, "UTF-16");
    }
}

// PowerPoint 2007 has the picture of a table of Excel in the VML of its slide.
#[test]
fn a_table_of_another_app_is_drawn_as_the_picture_of_it() {
    let drawn = |vml: &str| {
        let deck = deck_after(|package| {
            let [slide, drawing, picture] =
                ["slides/slide2.xml", "drawings/vmlDrawing1.vml", "media/image9.png"].map(|its| format!("/ppt/{its}"));
            let green = DynamicImage::from(RgbImage::from_pixel(8, 8, Rgb([0, 0xC0, 0])));
            package.set_part(&picture, written(&green, ImageFormat::Png));
            package.content_types.add_override(&picture, "image/png");
            let id = related(package, &drawing, "image", &picture);
            package.set_part(&drawing, vml.replace("rId", &id).into_bytes());
            let kind = "application/vnd.openxmlformats-officedocument.vmlDrawing";
            package.content_types.add_override(&drawing, kind);
            related(package, &slide, "vmlDrawing", &drawing);
            let its = r#"<p:oleObj spid="_x0000_s1026" name="Worksheet" r:id="rId99" imgW="100" imgH="100" progId="Excel.Sheet.12"><p:embed/></p:oleObj>"#;
            put(package, &slide, "</p:spTree>", &frame("ole", its));
        });
        colors(deck, 1, [(700, 100), (480, 270)])
    };
    let shapes = r#"<xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office"><v:shape id="_x0000_s1025"/><v:shape id="_x0000_s1026"><v:imagedata o:relid="rId" o:title=""/></v:shape></xml>"#;
    assert!(drawn(shapes).iter().all(|its| is_near(*its, [0, 0xC0, 0])));
    // It is crossed out where its picture is not found.
    let [beside, middle] = drawn(&shapes.replace("s1026", "s1027"));
    assert!(beside == [255; 3] && middle != [255; 3], "{beside:?} {middle:?}");
}

/// The deck with a diagram over the whole of its second slide: `model` is what its data has, `colors` how its colors are
/// told, and `drawn` the shapes that it was drawn with.
fn with_diagram(model: &str, colors: &str, drawn: &str) -> Vec<u8> {
    const DSP: &str = "http://schemas.microsoft.com/office/drawing/2008/diagram";
    const DGM: &str = "http://schemas.openxmlformats.org/drawingml/2006/diagram";
    const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
    deck_after(|package| {
        let slide = "/ppt/slides/slide2.xml";
        let drawn = format!(
            r#"<dsp:drawing xmlns:dsp="{DSP}" xmlns:a="{A}"><dsp:spTree><dsp:nvGrpSpPr><dsp:cNvPr id="0" name=""/><dsp:cNvGrpSpPr/></dsp:nvGrpSpPr><dsp:grpSpPr/>{drawn}</dsp:spTree></dsp:drawing>"#
        );
        package.set_part("/ppt/diagrams/drawing1.xml", drawn.into_bytes());
        let kind = "http://schemas.microsoft.com/office/2007/relationships/diagramDrawing";
        let drawn = package
            .get_or_create_part_rels(slide)
            .add(kind, "../diagrams/drawing1.xml");
        let data = format!(
            r#"<dgm:dataModel xmlns:dgm="{DGM}" xmlns:a="{A}">{model}<dgm:extLst><a:ext uri="{DSP}"><dsp:dataModelExt xmlns:dsp="{DSP}" relId="{drawn}" minVer="{DGM}"/></a:ext></dgm:extLst></dgm:dataModel>"#
        );
        package.set_part("/ppt/diagrams/data1.xml", data.into_bytes());
        let colors = format!(r#"<dgm:colorsDef xmlns:dgm="{DGM}" xmlns:a="{A}">{colors}</dgm:colorsDef>"#);
        package.set_part("/ppt/diagrams/colors1.xml", colors.into_bytes());
        for (part, kind) in [
            ("drawing1", "ms-office.drawingml.diagramDrawing"),
            ("data1", "openxmlformats-officedocument.drawingml.diagramData"),
            ("colors1", "openxmlformats-officedocument.drawingml.diagramColors"),
        ] {
            let kind = format!("application/vnd.{kind}+xml");
            package
                .content_types
                .add_override(&format!("/ppt/diagrams/{part}.xml"), &kind);
        }
        let data = related(package, slide, "diagramData", "/ppt/diagrams/data1.xml");
        let colors = related(package, slide, "diagramColors", "/ppt/diagrams/colors1.xml");
        let its = format!(r#"<dgm:relIds xmlns:dgm="{DGM}" r:dm="{data}" r:lo="" r:qs="" r:cs="{colors}"/>"#);
        put(package, slide, "</p:spTree>", &frame("diagram", &its));
    })
}

/// One of the shapes that a diagram was drawn with, over the right half of it: in the color `fill`, and with `text`.
fn of_diagram(fill: &str, text: &str) -> String {
    format!(
        r#"<dsp:sp modelId="{{1}}"><dsp:nvSpPr><dsp:cNvPr id="0" name=""/><dsp:cNvSpPr/></dsp:nvSpPr><dsp:spPr><a:xfrm><a:off x="6096000" y="0"/><a:ext cx="6096000" cy="6858000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="{fill}"/></a:solidFill></dsp:spPr><dsp:style><a:lnRef idx="0"><a:scrgbClr r="0" g="0" b="0"/></a:lnRef><a:fillRef idx="0"><a:scrgbClr r="0" g="0" b="0"/></a:fillRef><a:effectRef idx="0"><a:scrgbClr r="0" g="0" b="0"/></a:effectRef><a:fontRef idx="minor"><a:schemeClr val="lt1"/></a:fontRef></dsp:style><dsp:txBody><a:bodyPr wrap="square" lIns="0" tIns="0" rIns="0" bIns="0" anchor="ctr"/><a:lstStyle/><a:p><a:pPr algn="ctr"/><a:r>{text}</a:r></a:p></dsp:txBody><dsp:txXfrm><a:off x="6096000" y="0"/><a:ext cx="6096000" cy="6858000"/></dsp:txXfrm></dsp:sp>"#
    )
}

// PowerPoint keeps with a diagram the shapes that it drew it with.
#[test]
fn a_diagram_is_drawn_with_its_text() {
    let model = "<dgm:ptLst/><dgm:cxnLst/><dgm:bg/><dgm:whole/>";
    let red = r#"<a:rPr sz="20000"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:rPr><a:t>■</a:t>"#;
    let is = colors(
        with_diagram(model, "", &of_diagram("00C000", red)),
        1,
        [(500, 20), (720, 270)],
    );
    assert!(is_near(is[0], [0, 0xC0, 0]) && is_near(is[1], [255, 0, 0]), "{is:?}");
}

// PowerPoint keeps with the shapes the color of its style for a text, white, whatever the colors of the diagram have for it.
#[test]
fn a_diagram_has_what_is_told_beside_its_shapes() {
    let model = r#"<dgm:ptLst><dgm:pt modelId="{1}" type="pres"><dgm:prSet presStyleLbl="node1"/><dgm:spPr/></dgm:pt></dgm:ptLst><dgm:cxnLst/><dgm:bg><a:solidFill><a:srgbClr val="00C000"/></a:solidFill></dgm:bg><dgm:whole/>"#;
    let label = |name: &str, color: &str| {
        format!(
            r#"<dgm:styleLbl name="{name}"><dgm:fillClrLst/><dgm:txFillClrLst meth="repeat"><a:srgbClr val="{color}"/></dgm:txFillClrLst></dgm:styleLbl>"#
        )
    };
    let labels = label("node0", "FFFF00") + &label("node1", "FF0000");
    // Down from 120 across and 135 down, and then across to 360.
    let line = r#"<dsp:sp modelId="{2}"><dsp:nvSpPr><dsp:cNvPr id="0" name=""/><dsp:cNvSpPr/></dsp:nvSpPr><dsp:spPr><a:xfrm><a:off x="1524000" y="1714500"/><a:ext cx="3048000" cy="3429000"/></a:xfrm><a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l="0" t="0" r="0" b="0"/><a:pathLst><a:path><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="0" y="3429000"/></a:lnTo><a:lnTo><a:pt x="3048000" y="3429000"/></a:lnTo></a:path></a:pathLst></a:custGeom><a:noFill/><a:ln w="127000"><a:solidFill><a:srgbClr val="0000FF"/></a:solidFill></a:ln></dsp:spPr></dsp:sp>"#;
    let text = r#"<a:rPr sz="20000"/><a:t>■</a:t>"#;
    let deck = with_diagram(model, &labels, &(line.to_owned() + &of_diagram("FFFFFF", text)));
    let is = colors(deck, 1, [(20, 20), (120, 270), (240, 405), (500, 20), (720, 270)]);
    let its = [[0, 0xC0, 0], [0, 0, 255], [0, 0, 255], [255; 3], [255, 0, 0]];
    assert!(is.into_iter().zip(its).all(|(is, its)| is_near(is, its)), "{is:?}");
}

#[test]
fn a_line_is_drawn_whatever_it_tells_of_its_size() {
    // From 100 to 400 across, at 100 down.
    for (size, end) in [("", 3_810_000), (r#" w="100" h="0""#, 100), (r#" h="0""#, 3_810_000)] {
        let across = format!(
            r#"<a:custGeom><a:avLst/><a:pathLst><a:path{size}><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="{end}" y="0"/></a:lnTo></a:path></a:pathLst></a:custGeom><a:noFill/><a:ln w="127000"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln>"#
        );
        let deck = changed(&with_geometry(&across), |package| {
            put(package, "/ppt/slides/slide2.xml", r#"cy="3810000""#, r#"cy="0""#);
        });
        let [middle, end, after] = colors(deck, 1, [(250, 100), (390, 100), (420, 100)]);
        let red = [255, 0, 0];
        assert!(is_near(middle, red) && is_near(end, red), "{size}: {middle:?} {end:?}");
        assert_eq!(after, [255; 3], "{size}");
    }
}

#[test]
fn each_slice_of_a_pie_is_of_its_own_color() {
    let pie = format!(
        r#"<c:pieChart><c:varyColors val="1"/>{}<c:firstSliceAng val="0"/></c:pieChart>"#,
        series(0, [2, 1, 1])
    );
    // From the top on, clockwise: a half, and two quarters.
    let is = colors(with_chart(&pie), 1, [(600, 270), (400, 350), (400, 190)]);
    for (is, its) in is
        .into_iter()
        .zip([[0x4F, 0x81, 0xBD], [0xC0, 0x50, 0x4D], [0x9B, 0xBB, 0x59]])
    {
        assert!(is_near(is, its), "{is:?} {its:?}");
    }
}

#[test]
fn a_chart_of_any_kind_that_is_drawn_has_its_series_in_their_colors() {
    let plot = |name: &str, how: &str, axes: &str| {
        let series = series(0, [3, 5, 4]) + &series(1, [4, 2, 6]);
        format!("<c:{name}>{how}{series}{axes}</c:{name}>")
    };
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let on_others = r#"<c:axId val="3"/><c:axId val="4"/>"#;
    let axes = axes(1, 2);
    let labels = r#"<c:dLbls><c:showVal val="1"/><c:showPercent val="1"/></c:dLbls>"#;
    let bars = plot(
        "barChart",
        r#"<c:barDir val="col"/><c:grouping val="clustered"/>"#,
        &(labels.to_owned() + on),
    );
    let lying = plot(
        "barChart",
        r#"<c:barDir val="bar"/><c:grouping val="percentStacked"/>"#,
        on,
    );
    let lines = plot(
        "lineChart",
        r#"<c:grouping val="standard"/>"#,
        &format!(r#"{labels}<c:marker val="1"/>{on}"#),
    );
    let areas = plot("areaChart", r#"<c:grouping val="stacked"/>"#, on);
    let radar = plot("radarChart", r#"<c:radarStyle val="filled"/>"#, on);
    let ring = plot(
        "doughnutChart",
        r#"<c:varyColors val="1"/>"#,
        &format!(r#"{labels}<c:holeSize val="50"/>"#),
    );
    let solid = plot("bar3DChart", r#"<c:barDir val="col"/><c:grouping val="standard"/>"#, on);
    let points = plot("scatterChart", r#"<c:scatterStyle val="smoothMarker"/>"#, on);
    let points = points.replace("c:val>", "c:yVal>").replace("c:cat>", "c:xVal>");
    let of_numbers = axes.replace("catAx", "valAx");
    let others = self::axes(3, 4);
    for (kind, plots) in [
        ("bars", format!("{bars}{axes}")),
        ("lying bars", format!("{lying}{axes}")),
        ("lines", format!("{lines}{axes}")),
        ("areas", format!("{areas}{axes}")),
        ("radar", format!("{radar}{axes}")),
        ("ring", ring),
        ("bars in 3D", format!("{solid}{axes}")),
        ("points", format!("{points}{of_numbers}")),
        (
            "two kinds",
            format!("{bars}{}{axes}{others}", lines.replace(on, on_others)),
        ),
    ] {
        let pixels = pixels(pdf_on_machine(&[], with_chart(&plots)), 1);
        for its in [[0x4F, 0x81, 0xBD], [0xC0, 0x50, 0x4D]] {
            let is_it = |[blue, green, red, _]: &&[u8; 4]| is_near([*red, *green, *blue], its);
            let count = pixels.iter().filter(is_it).count();
            assert!(count > 100, "{kind}: {count} of {its:?}");
        }
    }
}

/// What rpptx is given in place of the second slide of `deck`.
fn rewritten(deck: &[u8]) -> String {
    let mut package = OpcPackage::from_reader(Cursor::new(deck)).unwrap();
    rewrites::rewrite(&mut package);
    String::from_utf8(package.get_part("/ppt/slides/slide2.xml").unwrap().to_vec()).unwrap()
}

/// The ways that the shapes on `slide`, one that is rewritten, go.
fn forms(slide: &str) -> impl Iterator<Item = &str> {
    let forms = slide.split("<a:pathLst>").skip(1);
    forms.map(|its| its.split("</a:pathLst>").next().unwrap())
}

// 「Unsupported chart」 would be there for one with a gradient in it, and for a kind that nothing here draws.
#[test]
fn a_chart_that_is_not_drawn_does_not_go_without_a_word() {
    let bubbles = format!("<c:bubbleChart>{}</c:bubbleChart>", series(0, [1, 2, 3]));
    assert!(rewritten(&with_chart(&bubbles)).contains("このグラフは表示できません。"));
    // Its values are in the table alone.
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let (values, axes) = (series(0, [1, 2, 3]), axes(1, 2));
    let (before, kept) = values.split_once("<c:numCache>").unwrap();
    let (_, after) = kept.split_once("</c:numCache>").unwrap();
    let elsewhere = [before, after].concat();
    let bars = |series: &str| rewritten(&with_chart(&format!("<c:barChart>{series}{on}</c:barChart>{axes}")));
    assert!(bars(&elsewhere).contains("このグラフは表示できません。"));
    // PowerPoint leaves out one that is hidden there.
    let legend = |series: &str| {
        let deck = changed(
            &with_chart(&format!("<c:barChart>{series}{on}</c:barChart>{axes}")),
            |package| {
                put(
                    package,
                    "/ppt/charts/chart1.xml",
                    "<c:plotVisOnly",
                    "<c:legend/><c:plotVisOnly",
                );
            },
        );
        rewritten(&deck)
    };
    let both = legend(&(elsewhere + &series(1, [1, 2, 3])));
    assert!(
        !both.contains("<a:t>系列1</a:t>") && both.contains("<a:t>系列2</a:t>"),
        "{both}"
    );
    // Nor does it say anything of one that has none.
    let empty = rewritten(&with_chart("<c:doughnutChart/>"));
    assert!(
        !empty.contains("graphicFrame") && !empty.contains("このグラフ"),
        "{empty}"
    );
    let gradient = r#"<c:order val="0"/><c:spPr><a:gradFill><a:gsLst><a:gs pos="0"><a:srgbClr val="FF0000"/></a:gs><a:gs pos="100000"><a:srgbClr val="FFFF00"/></a:gs></a:gsLst><a:lin ang="5400000"/></a:gradFill></c:spPr>"#;
    let drawn = bars(&values.replace(r#"<c:order val="0"/>"#, gradient));
    assert!(
        drawn.contains("gradFill") && drawn.contains("名古屋") && !drawn.contains("graphicFrame"),
        "{drawn}"
    );
    // How wide its names are is not known where they are placed: none is to go on in the next line in a word.
    assert!(drawn.contains(WHOLE), "{drawn}");
}

// What stands in the file for a value that a label looks up is 「[値]」, in the language of who made it.
#[test]
fn a_chart_tells_its_names_and_the_values_that_its_labels_look_up() {
    let field =
        |kind: &str| format!(r#"<a:fld id="{{0}}" type="{kind}"><a:rPr sz="3200"/><a:t>[{kind}]</a:t></a:fld>"#);
    let kinds = ["SERIESNAME", "CATEGORYNAME", "VALUE", "CELLRANGE", "CELLREF"];
    let fields = kinds.map(field).join("");
    let cells = [("1", "減"), ("0", "計")].map(|(id, said)| {
        format!("<c15:dlblFTEntry><c15:txfldGUID>{{{id}}}</c15:txfldGUID><c15:f>D</c15:f><c15:dlblFieldTableCache><c:ptCount val=\"1\"/><c:pt idx=\"0\"><c:v>{said}</c:v></c:pt></c15:dlblFieldTableCache></c15:dlblFTEntry>")
    });
    let cell = format!(
        r#"<c:extLst><c:ext uri="{{1}}" xmlns:c15="http://schemas.microsoft.com/office/drawing/2012/chart"><c15:dlblFieldTable>{}</c15:dlblFieldTable></c:ext></c:extLst>"#,
        cells.concat()
    );
    let label = format!(
        r#"<c:dLbls><c:dLbl><c:idx val="1"/><c:tx><c:rich><a:bodyPr/><a:p>{fields}</a:p></c:rich></c:tx><c:showVal val="1"/>{cell}</c:dLbl><c:showVal val="0"/></c:dLbls><c:cat>"#
    );
    let range = r#"<c:extLst><c:ext uri="{0}" xmlns:c15="http://schemas.microsoft.com/office/drawing/2012/chart"><c15:datalabelsRange><c15:f>C</c15:f><c15:dlblRangeCache><c:ptCount val="3"/><c:pt idx="1"><c:v>増</c:v></c:pt></c15:dlblRangeCache></c15:datalabelsRange></c:ext></c:extLst></c:ser>"#;
    let named = r#"<c:order val="0"/><c:tx><c:v>売上</c:v></c:tx>"#;
    let series = series(0, [1, 25, 3])
        .replace(r#"<c:order val="0"/>"#, named)
        .replace("<c:cat>", &label)
        .replace("</c:ser>", range);
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let drawn = rewritten(&with_chart(&format!(
        "<c:barChart>{series}{on}</c:barChart>{}",
        axes(1, 2)
    )));
    assert!(drawn.contains("<a:t>売上大阪25増計</a:t>"), "{drawn}");
    assert!(drawn.contains(r#"sz="3200""#), "{drawn}");
}

#[test]
fn what_was_placed_by_hand_in_a_chart_is_there() {
    let points = |at: [f64; 2]| at.map(|its| (its * 12_700.).round());
    let layout = |sides: &[(&str, f64)], more: &str| {
        let sides = sides.iter().map(|(name, side)| format!(r#"<c:{name} val="{side}"/>"#));
        let modes = r#"<c:xMode val="edge"/><c:yMode val="edge"/>"#;
        let sides: String = sides.collect();
        format!("<c:layout><c:manualLayout>{more}{modes}{sides}</c:manualLayout></c:layout>")
    };
    // Where the shape is that has `what` in it, and how large.
    let place = |drawn: &str, what: &str| {
        let shape = drawn.split("<p:sp>").find(|its| its.contains(what)).unwrap();
        let side = |from: &str| between(shape, from, "\"").parse::<f64>().unwrap();
        [
            [side("<a:off x=\""), side("\" y=\"")],
            [side("<a:ext cx=\""), side("\" cy=\"")],
        ]
    };
    let paint = r#"<c:spPr><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></c:spPr>"#;
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let title = |said: &str, its: &str| {
        format!(
            "<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>{said}</a:t></a:r></a:p></c:rich></c:tx>{its}</c:title>"
        )
    };
    let bars = |layout: &str, more: &str| {
        let axes = axes(1, 2).replace("<c:majorGridlines/>", &format!("<c:majorGridlines/>{more}"));
        let series = series(0, [1, 2, 3]);
        rewritten(&with_chart(&format!(
            "{layout}<c:barChart>{series}{on}</c:barChart>{axes}{paint}"
        )))
    };
    let sides = [("x", 0.25), ("y", 0.2), ("w", 0.5), ("h", 0.6)];
    let inner = r#"<c:layoutTarget val="inner"/>"#;

    // That of the values alone: what is told along them is beside it.
    let of_axis = title("千円", &layout(&[("x", 0.05), ("y", 0.1)], ""));
    let drawn = bars(&layout(&sides, inner), &of_axis);
    let whole = [points([240., 108.]), points([480., 324.])];
    assert_eq!(place(&drawn, "00FF00"), whole);
    assert_eq!(place(&drawn, "東京")[0], points([244., 437.]));
    let [from, size] = place(&drawn, "<a:t>1</a:t>");
    assert!((from[0] + size[0] - 235. * 12_700.).abs() < 3., "{from:?} {size:?}");
    assert_eq!(place(&drawn, "千円")[0], points([48., 54.]));
    // That of what is told along them too.
    let [from, size] = place(&bars(&layout(&sides, ""), ""), "00FF00");
    let [left, top] = from;
    let [right, bottom] = [left + size[0], top + size[1]];
    assert!(
        left > whole[0][0] && bottom < points([0., 432.])[1],
        "{from:?} {size:?}"
    );
    // Half of the uppermost value is over them.
    assert!(
        (right - 720. * 12_700.).abs() < 3. && (top - 114. * 12_700.).abs() < 3.,
        "{from:?} {size:?}"
    );

    let pie = format!(
        "{}<c:pieChart>{}</c:pieChart>",
        layout(&sides, inner),
        series(0, [2, 1, 1])
    );
    let deck = changed(&with_chart(&pie), |package| {
        let chart = "/ppt/charts/chart1.xml";
        let title = title("売上", &layout(&[("x", 0.1), ("y", 0.5)], ""));
        put(package, chart, r#"<c:autoTitleDeleted val="1"/>"#, &title);
        let sides = [("x", 0.5), ("y", 0.25), ("w", 0.25), ("h", 0.5)];
        let legend = format!("<c:legend>{}</c:legend><c:plotVisOnly", layout(&sides, ""));
        put(package, chart, "<c:plotVisOnly", &legend);
    });
    let drawn = rewritten(&deck);
    assert_eq!(place(&drawn, "<a:arcTo"), [points([318., 108.]), points([324., 324.])]);
    assert_eq!(place(&drawn, "売上")[0], points([96., 270.]));
    for (at, name) in ["東京", "大阪", "名古屋"].into_iter().enumerate() {
        let [from, size] = place(&drawn, name);
        assert_eq!(
            (from, size[1]),
            (points([493., 135. + 90. * at as f64]), points([90., 0.])[0])
        );
    }
}

#[test]
fn a_chart_has_as_much_room_by_its_legend_wherever_that_was_moved() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let all: String = (0..3).map(|number| series(number, [1, 2, 3])).collect();
    let paint = r#"<c:spPr><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></c:spPr>"#;
    let deck = with_chart(&format!("<c:barChart>{all}{on}</c:barChart>{}{paint}", axes(1, 2)));
    let area = |side: &str, sides: Option<[f64; 2]>| {
        let layout = sides.map(|[wide, high]| {
            format!(
                r#"<c:layout><c:manualLayout><c:xMode val="edge"/><c:yMode val="edge"/><c:x val="0.1"/><c:y val="0.1"/><c:w val="{wide}"/><c:h val="{high}"/></c:manualLayout></c:layout>"#
            )
        });
        let legend = format!(
            r#"<c:legend><c:legendPos val="{side}"/>{}</c:legend><c:plotVisOnly"#,
            layout.unwrap_or_default()
        );
        let deck = changed(&deck, |package| {
            put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &legend);
        });
        let drawn = rewritten(&deck);
        let shape = drawn.split("<p:sp>").find(|its| its.contains("00FF00")).unwrap();
        between(shape, "<a:off ", "</a:xfrm>").to_owned()
    };
    // In more rows than it has under the chart, and side by side as it is not at the right of that.
    for (side, sides) in [("b", [0.1, 0.5]), ("r", [0.3, 0.05])] {
        assert_eq!(area(side, Some(sides)), area(side, None), "{side}");
    }
}

// What is beside the legend would be over the end of the name, or under it.
#[test]
fn a_name_that_is_longer_than_the_legend_that_was_placed_by_hand_is_in_more_rows() {
    let pie = series(0, [2, 1, 1]).replace("東京", "North America");
    let deck = changed(&with_chart(&format!("<c:pieChart>{pie}</c:pieChart>")), |package| {
        // It is 61 wide, and the name is 69 long with what is before it.
        let sides = r#"<c:x val="0.1"/><c:y val="0.1"/><c:w val="0.064"/><c:h val="0.3"/>"#;
        let legend = format!(
            r#"<c:legend><c:legendPos val="r"/><c:layout><c:manualLayout><c:xMode val="edge"/><c:yMode val="edge"/>{sides}</c:manualLayout></c:layout></c:legend><c:plotVisOnly"#
        );
        put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &legend);
    });
    let drawn = rewritten(&deck);
    let shape = drawn.split("<p:sp>").find(|its| its.contains("<a:t>North")).unwrap();
    assert!(shape.contains("<a:t>America</a:t>"), "{shape}");
    assert!(shape.contains(r#"sz="1000""#), "{shape}");
}

// With as much room before its name as a line has, that would be smaller in the place that PowerPoint gave the legend.
#[test]
fn a_series_without_a_line_has_only_its_mark_before_its_name_in_a_legend() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let from = |line: &str| -> [f64; 2] {
        let looks = format!(
            r#"<c:tx><c:v>売上</c:v></c:tx><c:spPr><a:ln w="19050">{line}</a:ln></c:spPr><c:marker><c:symbol val="square"/><c:size val="5"/><c:spPr><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></c:spPr></c:marker><c:cat>"#
        );
        let lines = series(0, [1, 3, 2]).replace("<c:cat>", &looks);
        let deck = with_chart(&format!("<c:lineChart>{lines}{on}</c:lineChart>{}", axes(1, 2)));
        let deck = changed(&deck, |package| {
            let legend = r#"<c:legend><c:legendPos val="r"/></c:legend><c:plotVisOnly"#;
            put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", legend);
        });
        let drawn = rewritten(&deck);
        // The last of them is that in the legend.
        let of_mark = drawn
            .split("<p:sp>")
            .filter(|its| its.contains("00FF00"))
            .last()
            .unwrap();
        assert_eq!(between(of_mark, "<a:ext cx=\"", "\""), "63500", "{of_mark}");
        let of_name = drawn.split("<p:sp>").find(|its| its.contains("売上")).unwrap();
        [of_mark, of_name].map(|its| between(its, "<a:off x=\"", "\"").parse::<f64>().unwrap() / 12_700.)
    };
    let [mark, name] = from("<a:noFill/>");
    assert!((name - mark - 8.5).abs() < 0.01, "{mark} {name}");
    // The line goes as far to the left of the mark as to the right of it.
    let [mark, name] = from(r#"<a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#);
    assert!((name - mark - 14.5).abs() < 0.01, "{mark} {name}");
}

#[test]
fn the_names_in_a_legend_are_in_one_row_where_there_is_room_for_that() {
    let names = ["東", "大", "名"].map(|its| its.repeat(29));
    let all = ["東京", "大阪", "名古屋"].iter().zip(&names);
    let series = all.fold(series(0, [2, 1, 1]), |series, (from, to)| series.replace(from, to));
    let deck = changed(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")), |package| {
        let legend = r#"<c:legend><c:legendPos val="b"/></c:legend><c:plotVisOnly"#;
        put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", legend);
    });
    let drawn = rewritten(&deck);
    let row = |name: &String| {
        let shape = drawn.split("<p:sp>").find(|its| its.contains(name)).unwrap();
        assert!(shape.contains(r#"sz="1000""#), "{shape}");
        between(shape, "\" y=\"", "\"").to_owned()
    };
    let [first, second, third] = [0, 1, 2].map(|at| row(&names[at]));
    assert!(first == second && second == third, "{first} {second} {third}");
}

// Capitals are wider than the other letters are.
#[test]
fn a_name_in_capitals_in_a_legend_is_not_over_the_next_one() {
    let names = [("東京", "NORTH AMERICA"), ("大阪", "LATIN AMERICA")].into_iter();
    let series = names.fold(series(0, [2, 1, 1]), |series, (from, to)| series.replace(from, to));
    let deck = changed(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")), |package| {
        let legend = r#"<c:legend><c:legendPos val="b"/></c:legend><c:plotVisOnly"#;
        put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", legend);
        put(package, "/ppt/theme/theme1.xml", "Calibri", "Arial");
    });
    let drawn = rewritten(&deck);
    let left = |name: &str| {
        let shape = drawn.split("<p:sp>").find(|its| its.contains(name)).unwrap();
        between(shape, "<a:off x=\"", "\"").parse::<f64>().unwrap() / 12_700.
    };
    // In Arial the first of them is 84 long, and what is before the second one begins 9 before that.
    assert!(left("LATIN AMERICA") - left("NORTH AMERICA") > 93., "{drawn}");
}

#[test]
fn a_legend_has_the_series_in_the_order_that_they_are_seen_in() {
    let all: String = (0..3).map(|number| series(number, [1, 2, 3])).collect();
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let told = |way: &str, grouping: &str, side: &str, more: &str| -> String {
        let how = format!(r#"<c:barDir val="{way}"/><c:grouping val="{grouping}"/>"#);
        let axes = axes(1, 2).replacen("minMax", if more == "maxMin" { more } else { "minMax" }, 1);
        let deck = changed(
            &with_chart(&format!("<c:barChart>{how}{all}{on}</c:barChart>{axes}")),
            |package| {
                let entry = if more == "maxMin" { "" } else { more };
                let legend = format!(r#"<c:legend><c:legendPos val="{side}"/>{entry}</c:legend><c:plotVisOnly"#);
                put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &legend);
            },
        );
        let drawn = rewritten(&deck);
        let said = drawn.split("<a:t>系列").skip(1);
        said.map(|its| its.split_once('<').unwrap().0).collect()
    };
    // Bars that lie have the first of them at the bottom, and so do those that are one on the other.
    assert_eq!(told("bar", "clustered", "b", ""), "321");
    assert_eq!(told("bar", "clustered", "r", "maxMin"), "123");
    assert_eq!(told("bar", "stacked", "r", ""), "123");
    assert_eq!(told("col", "stacked", "r", ""), "321");
    assert_eq!(told("col", "stacked", "b", ""), "123");
    assert_eq!(told("col", "clustered", "r", ""), "123");
    // They are counted as the table has them.
    let without = r#"<c:legendEntry><c:idx val="0"/><c:delete val="1"/></c:legendEntry>"#;
    assert_eq!(told("col", "stacked", "r", without), "32");
}

// No more than ten steps, and to where Excel has an axis end.
#[test]
fn an_axis_tells_the_values_that_powerpoint_has_along_it() {
    let told = |kind: &str, series: &str, axes: &str| -> String {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let drawn = rewritten(&with_chart(&format!("<c:{kind}>{series}{on}</c:{kind}>{axes}")));
        let said = drawn.split("<a:t>").skip(1).map(|its| its.split_once('<').unwrap().0);
        let said: Vec<&str> = said.filter(|its| its.parse::<f64>().is_ok()).collect();
        said.join(" ")
    };
    let axes = axes(1, 2);
    let bars = |values: [i32; 3], axes: &str| told("barChart", &series(0, values), axes);
    assert_eq!(bars([2, 4, 5], &axes), "0 1 2 3 4 5 6");
    assert_eq!(bars([100; 3], &axes), "0 20 40 60 80 100 120");
    assert_eq!(bars([97, 100, 103], &axes), "94 95 96 97 98 99 100 101 102 103 104");
    // One that is solid may end with the greatest of its values.
    let solid = told("bar3DChart", &series(0, [3, 5, 4]), &axes);
    assert_eq!(solid, "0 0.5 1 1.5 2 2.5 3 3.5 4 4.5 5");

    // Where it is told how far it goes, the values may go on far beyond that, or not nearly to there.
    let up_to = |ends: &str| {
        let (names, values) = axes.split_once("<c:valAx>").unwrap();
        let values = values.replace("</c:scaling>", &format!("{ends}</c:scaling>"));
        format!("{names}<c:valAx>{values}")
    };
    let tens = "0 10 20 30 40 50 60 70 80 90 100";
    assert_eq!(bars([20, 30, 1000], &up_to(r#"<c:max val="100"/>"#)), tens);
    assert_eq!(bars([2, 5, 8], &up_to(r#"<c:max val="100"/><c:min val="0"/>"#)), tens);

    // Long names that go down leave them a place that is not as high.
    let down = r#"<c:txPr><a:bodyPr rot="-5400000"/><a:p/></c:txPr><c:crossAx val="2"/>"#;
    let large = r#"<c:txPr><a:bodyPr/><a:p><a:pPr><a:defRPr sz="4000"/></a:pPr></a:p></c:txPr><c:crossAx val="1"/>"#;
    let low = axes
        .replace(r#"<c:crossAx val="2"/>"#, down)
        .replace(r#"<c:crossAx val="1"/>"#, large);
    let named = series(0, [2, 4, 7]).replace("東京", &"東".repeat(25));
    assert_eq!(told("barChart", &named, &low), "0 2 4 6 8");
}

// Half of what is told at the end of an axis is beyond that.
#[test]
fn what_is_told_at_the_end_of_an_axis_is_in_the_chart() {
    let large = r#"<c:txPr><a:bodyPr/><a:p><a:pPr><a:defRPr sz="4000"/></a:pPr></a:p></c:txPr><c:crossAx val="1"/>"#;
    let axes = axes(1, 2).replace(r#"<c:crossAx val="1"/>"#, large);
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let middle = |way: &str| -> [f64; 2] {
        let series = series(0, [10, 20, 37]);
        let bars = format!(r#"<c:barChart><c:barDir val="{way}"/>{series}{on}</c:barChart>{axes}"#);
        let drawn = rewritten(&with_chart(&bars));
        let shape = drawn.split("<p:sp>").find(|its| its.contains("<a:t>40</a:t>")).unwrap();
        let side = |its: &str| between(shape, its, "\"").parse::<f64>().unwrap() / 12_700.;
        [
            side("<a:off x=\"") + side("<a:ext cx=\"") / 2.,
            side("\" y=\"") + side("\" cy=\"") / 2.,
        ]
    };
    let [_, down] = middle("col");
    assert!((24. ..60.).contains(&down), "{down}");
    let [across, _] = middle("bar");
    assert!((900. ..938.).contains(&across), "{across}");
}

#[test]
fn a_long_name_in_a_legend_is_in_more_rows_and_is_not_smaller() {
    let name = "東".repeat(60);
    let pie = format!(
        "<c:pieChart>{}</c:pieChart>",
        series(0, [2, 1, 1]).replace("東京", &name)
    );
    for side in ["r", "b"] {
        let deck = changed(&with_chart(&pie), |package| {
            let legend = format!(r#"<c:legend><c:legendPos val="{side}"/></c:legend><c:plotVisOnly"#);
            put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &legend);
        });
        let drawn = rewritten(&deck);
        let shape = drawn.split("<p:sp>").find(|its| its.contains("東東")).unwrap();
        let said: Vec<&str> = shape
            .split("<a:t>")
            .skip(1)
            .map(|its| its.split_once('<').unwrap().0)
            .collect();
        assert_eq!(said.concat(), name);
        assert_eq!(said.len(), if side == "r" { 2 } else { 1 });
        assert!(shape.contains(r#"sz="1000""#), "{shape}");
    }
}

#[test]
fn the_labels_of_thin_slices_are_not_over_one_another() {
    let labels = r#"<c:dLbls><c:showCatName val="1"/></c:dLbls><c:cat>"#;
    let series = series(0, [96, 2, 2])
        .replace("<c:cat>", labels)
        .replace("大阪", "大阪府大阪市");
    let drawn = rewritten(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")));
    let place = |name: &str| -> [f64; 2] {
        let shape = drawn.split("<p:sp>").find(|its| its.contains(name)).unwrap();
        ["\" y=\"", "\" cy=\""].map(|its| between(shape, its, "\"").parse::<f64>().unwrap())
    };
    let [[one, high], [other, _]] = ["大阪", "名古屋"].map(place);
    // The one that is higher than the other is over that.
    assert!(high > 100_000. && other + high <= one + 3., "{one} {other} {high}");
}

#[test]
fn a_label_that_would_be_over_another_in_a_pie_is_outside_of_it() {
    let labels = r#"<c:dLbls><c:txPr><a:bodyPr/><a:p><a:pPr><a:defRPr sz="8000"/></a:pPr></a:p></c:txPr><c:showPercent val="1"/></c:dLbls><c:cat>"#;
    let series = series(0, [12, 78, 10]).replace("<c:cat>", labels);
    let drawn = rewritten(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")));
    let sides = |said: &str| {
        let shape = drawn.split("<p:sp>").find(|its| its.contains(said)).unwrap();
        let [left, wide] = ["<a:off x=\"", "<a:ext cx=\""].map(|its| between(shape, its, "\"").parse::<f64>().unwrap());
        [left, left + wide]
    };
    let [inside, outside] = ["<a:t>12%<", "<a:t>10%<"].map(sides);
    // The middle of the pie is at that of the chart.
    assert!(inside[0] < 480. * 12_700. && inside[1] > 480. * 12_700., "{inside:?}");
    assert!(outside[1] < inside[0], "{outside:?} {inside:?}");
}

#[test]
fn a_slice_that_is_apart_from_the_others_is_drawn_so() {
    let apart = r#"<c:explosion val="25"/><c:dPt><c:idx val="1"/><c:explosion val="0"/></c:dPt><c:cat>"#;
    let series = series(0, [2, 1, 1]).replace("<c:cat>", apart);
    let drawn = rewritten(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")));
    let points: Vec<Vec<[f64; 2]>> = forms(&drawn)
        .map(|form| {
            let points = form.split("<a:pt ").skip(1);
            let side = |point: &str, name: &str| between(point, name, "\"").parse::<f64>().unwrap() / 12_700.;
            points.map(|its| [side(its, "x=\""), side(its, "y=\"")]).collect()
        })
        .collect();
    // From where each begins at the edge, and to the middle of it: all of it is in the place that a whole pie has.
    let radius = 250.8 / 1.25;
    let is_at = |is: [f64; 2], its: [f64; 2]| is.iter().zip(its).all(|(is, its)| (is - its).abs() < 0.01);
    let [first, second, ..] = &points[..] else {
        panic!("{drawn}");
    };
    let moved = 250.8 + radius / 4.;
    assert!(is_at(first[0], [moved, 250.8 - radius]), "{first:?}");
    assert!(is_at(first[1], [moved, 250.8]), "{first:?}");
    assert!(is_at(second[0], [250.8, 250.8 + radius]), "{second:?}");
    assert!(is_at(second[1], [250.8; 2]), "{second:?}");
}

#[test]
fn a_long_title_of_a_chart_has_the_place_of_all_its_rows() {
    let high = |title: &str| -> f64 {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let bars = format!("<c:barChart>{}{on}</c:barChart>{}", series(0, [1, 2, 3]), axes(1, 2));
        let deck = changed(&with_chart(&bars), |package| {
            let its = format!(
                "<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>{title}</a:t></a:r></a:p></c:rich></c:tx></c:title>"
            );
            let from = r#"<c:autoTitleDeleted val="1"/>"#;
            put(package, "/ppt/charts/chart1.xml", from, &its);
        });
        let drawn = rewritten(&deck);
        let shape = drawn.split("<p:sp>").find(|shape| shape.contains(title)).unwrap();
        let from = shape.split_once(r#"cy=""#).unwrap().1;
        from.split_once('"').unwrap().0.parse().unwrap()
    };
    let one = high("売上の推移");
    assert!(high(&"売上の推移".repeat(20)) > one * 1.5);
}

#[test]
fn a_chart_is_called_what_powerpoint_calls_it() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let said = |title: &str, series: &str| -> Vec<String> {
        let axes = axes(1, 2).replace("<c:majorGridlines/>", &format!("<c:majorGridlines/>{title}"));
        let deck = changed(
            &with_chart(&format!("<c:barChart>{series}{on}</c:barChart>{axes}")),
            |package| {
                put(
                    package,
                    "/ppt/charts/chart1.xml",
                    r#"<c:autoTitleDeleted val="1"/>"#,
                    title,
                );
            },
        );
        let drawn = rewritten(&deck);
        let said = drawn.split("<a:t>").skip(1);
        let said = said.map(|its| its.split_once('<').unwrap().0.to_owned());
        said.filter(|its| ["系列1", "売上", "グラフ タイトル", "軸ラベル"].contains(&its.as_str()))
            .collect()
    };
    let one = series(0, [1, 2, 3]);
    let named = one.replace(
        r#"<c:order val="0"/>"#,
        r#"<c:order val="0"/><c:tx><c:v>売上</c:v></c:tx>"#,
    );
    let two = named.clone() + &series(1, [1, 2, 3]);
    let title = "<c:title><c:overlay val=\"0\"/></c:title>";
    assert_eq!(said("", &one), [""; 0]);
    assert_eq!(said("", &named), ["売上"]);
    assert_eq!(said("", &two), [""; 0]);
    let sorted = |series: &str| {
        let mut said = said(title, series);
        said.sort();
        said
    };
    assert_eq!(sorted(&one), ["グラフ タイトル", "軸ラベル"]);
    assert_eq!(sorted(&named), ["売上", "軸ラベル"]);
    assert_eq!(sorted(&two), ["グラフ タイトル", "軸ラベル"]);
    // The place in the table that it has its name from is empty.
    let nameless =
        r#"<c:order val="0"/><c:tx><c:strRef><c:strCache><c:ptCount val="1"/></c:strCache></c:strRef></c:tx>"#;
    let nameless = one.replace(r#"<c:order val="0"/>"#, nameless);
    assert_eq!(sorted(&nameless), ["軸ラベル"]);
}

#[test]
fn what_lies_over_the_values_of_a_chart_is_seen() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let area = r#"<c:spPr><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></c:spPr>"#;
    let bars = format!(
        "<c:barChart>{}{on}</c:barChart>{}{area}",
        series(0, [1, 2, 3]),
        axes(1, 2)
    );
    let deck = changed(&with_chart(&bars), |package| {
        let chart = "/ppt/charts/chart1.xml";
        let title = r#"<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>推移</a:t></a:r></a:p></c:rich></c:tx><c:overlay val="1"/></c:title>"#;
        put(package, chart, r#"<c:autoTitleDeleted val="1"/>"#, title);
        let legend = r#"<c:legend><c:overlay val="1"/></c:legend><c:plotVisOnly"#;
        put(package, chart, "<c:plotVisOnly", legend);
    });
    let drawn = rewritten(&deck);
    let at = |its: &str| drawn.find(its).unwrap();
    assert!(at("00FF00") < at("推移") && at("00FF00") < at("系列1"), "{drawn}");
}

// A chart of bars that lie has them one over the other, and they are longer than most.
#[test]
fn the_long_names_beside_a_chart_do_not_lie_over_one_another() {
    let named = |many: usize| -> [f64; 2] {
        let name = "東".repeat(many);
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let bars = format!(
            r#"<c:barChart><c:barDir val="bar"/>{}{on}</c:barChart>{}"#,
            series(0, [1, 2, 3]).replace("東京", &name),
            axes(1, 2).replace(r#"<c:axPos val="b"/>"#, r#"<c:axPos val="l"/>"#)
        );
        let drawn = rewritten(&with_chart(&bars));
        let shape = drawn.split("<p:sp>").find(|its| its.contains(&name)).unwrap();
        [r#" cx=""#, r#" sz=""#].map(|its| {
            let from = shape.split_once(its).unwrap().1;
            from.split_once('"').unwrap().0.parse().unwrap()
        })
    };
    let [narrow, size] = named(100);
    assert_eq!(size, 1000.);
    // In as many rows as one of the three has a place for: in wider ones, and then in smaller letters.
    let [wide, size] = named(550);
    assert!(wide > narrow * 1.3 && size == 1000., "{wide} {narrow} {size}");
    let [widest, size] = named(1500);
    assert!(
        (wide..wide * 1.01).contains(&widest) && (600. ..800.).contains(&size),
        "{size}"
    );
}

/// What is between `from` and `to` in `text`, where they are first.
fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    text.split_once(from).unwrap().1.split_once(to).unwrap().0
}

#[test]
fn the_names_under_a_chart_go_the_way_that_they_are_told_and_are_not_over_one_another() {
    let named = |name: &str, turned: &str| {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let told = format!(r#"<c:txPr><a:bodyPr rot="{turned}"/><a:p/></c:txPr><c:crossAx val="2"/>"#);
        let bars = format!(
            "<c:barChart>{}{on}</c:barChart>{}",
            series(0, [1, 2, 3]).replace("東京", name),
            axes(1, 2).replace(r#"<c:crossAx val="2"/>"#, &told)
        );
        let drawn = rewritten(&with_chart(&bars));
        let shape = drawn.split("<p:sp>").find(|its| its.contains("<a:t>東")).unwrap();
        [["<a:xfrm rot=\"", "\""], ["<a:t>", "</a:t>"]].map(|[from, to]| between(shape, from, to).to_owned())
    };
    for (turned, its) in [
        ("-5400000", "16200000"),
        ("5400000", "5400000"),
        ("-2700000", "18900000"),
    ] {
        assert_eq!(named("東京", turned), [its, "東京"]);
    }
    // In one row, as those beside it are as near as that is high.
    let [_, said] = named(&"東".repeat(200), "-2700000");
    assert!(
        said.ends_with('…') && (20..60).contains(&said.chars().count()),
        "{said}"
    );
    // One that may go either way is level where all of its rows have a place.
    let long = "東".repeat(120);
    assert_eq!(named(&long, "0"), ["0", &long]);
}

#[test]
fn a_name_under_a_chart_has_the_place_of_no_more_rows_than_it_is_in() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let high = |many: usize| -> String {
        let name = "東".repeat(many);
        let series = series(0, [1, 2, 3]).replace("東京", &name);
        let bars = format!("<c:barChart>{series}{on}</c:barChart>{}", axes(1, 2));
        let drawn = rewritten(&with_chart(&bars));
        let shape = drawn.split("<p:sp>").find(|its| its.contains(&name)).unwrap();
        between(shape, "\" cy=\"", "\"").to_owned()
    };
    // A place is as wide as 30 of them.
    assert_eq!([2, 28, 40].map(high), ["165100", "165100", "330200"]);
}

// Those of Calibri are narrower than most, and those of Verdana wider.
#[test]
fn the_names_under_a_chart_are_as_large_as_the_letters_of_their_font_let_them_be() {
    let size = |of_theme: &str, own: &str| -> String {
        let looks = format!(
            r#"<c:txPr><a:bodyPr/><a:p><a:pPr><a:defRPr sz="7000">{own}</a:defRPr></a:pPr></a:p></c:txPr><c:crossAx val="2"/>"#
        );
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let bars = format!(
            "<c:barChart>{}{on}</c:barChart>{}",
            series(0, [1, 2, 3]).replace("東京", "Kategorie 1"),
            axes(1, 2).replace(r#"<c:crossAx val="2"/>"#, &looks)
        );
        let deck = changed(&with_chart(&bars), |package| {
            put(package, "/ppt/theme/theme1.xml", "Calibri", of_theme);
        });
        let drawn = rewritten(&deck);
        let shape = drawn.split("<p:sp>").find(|its| its.contains("Kategorie")).unwrap();
        between(shape, " sz=\"", "\"").to_owned()
    };
    assert_eq!(size("Calibri", ""), "7000");
    assert_eq!(size("Verdana", ""), "6300");
    assert_eq!(size("Verdana", r#"<a:latin typeface="+mn-lt"/>"#), "6300");
    assert_eq!(size("Verdana", r#"<a:latin typeface="Calibri"/>"#), "7000");
}

// 「'24」 is not as long as three figures are.
#[test]
fn years_under_a_chart_are_level_where_they_have_a_place() {
    let large = r#"<c:txPr><a:bodyPr/><a:p><a:pPr><a:defRPr sz="19000"/></a:pPr></a:p></c:txPr><c:crossAx val="2"/>"#;
    let years = ["東京", "大阪", "名古屋"].into_iter().zip(["'24", "'25", "'26"]);
    let series = years.fold(series(0, [1, 2, 3]), |series, (from, to)| series.replace(from, to));
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let bars = format!(
        "<c:barChart>{series}{on}</c:barChart>{}",
        axes(1, 2).replace(r#"<c:crossAx val="2"/>"#, large)
    );
    let drawn = rewritten(&with_chart(&bars));
    let shape = drawn.split("<p:sp>").find(|its| its.contains(r#"sz="19000""#)).unwrap();
    assert_eq!(between(shape, "<a:xfrm rot=\"", "\""), "0", "{shape}");
}

#[test]
fn a_label_is_beside_the_mark_that_it_is_of_and_not_over_it() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let place = |size: u32, way: &str| {
        let looks = format!(
            r#"<c:marker><c:symbol val="circle"/><c:size val="4"/></c:marker><c:dPt><c:idx val="1"/><c:marker><c:symbol val="circle"/><c:size val="{size}"/></c:marker></c:dPt><c:dLbls>{way}<c:showVal val="1"/></c:dLbls><c:cat>"#
        );
        let lines = series(0, [10, 31, 27]).replace("<c:cat>", &looks);
        let drawn = rewritten(&with_chart(&format!(
            "<c:lineChart>{lines}{on}</c:lineChart>{}",
            axes(1, 2)
        )));
        let shape = drawn.split("<p:sp>").find(|its| its.contains("<a:t>31</a:t>")).unwrap();
        let off = between(shape, "<a:off ", "/>");
        ["x=\"", "y=\""].map(|its| between(off, its, "\"").parse::<f64>().unwrap() / 12_700.)
    };
    for (way, by) in [
        ("", [20., 0.]),
        (r#"<c:dLblPos val="l"/>"#, [-20., 0.]),
        (r#"<c:dLblPos val="t"/>"#, [0., -20.]),
        (r#"<c:dLblPos val="b"/>"#, [0., 20.]),
        (r#"<c:dLblPos val="ctr"/>"#, [0., 0.]),
    ] {
        let (small, large) = (place(4, way), place(44, way));
        let is = [0, 1].map(|side| large[side] - small[side]);
        assert!(
            (is[0] - by[0]).abs() < 0.01 && (is[1] - by[1]).abs() < 0.01,
            "{way}: {is:?}"
        );
    }
}

#[test]
fn a_label_that_was_moved_by_hand_is_where_it_was_put() {
    let labels = |by: [f64; 2], more: &str| {
        let [x, y] = by;
        format!(
            r#"<c:dLbls><c:dLbl><c:idx val="0"/><c:layout><c:manualLayout><c:x val="{x}"/><c:y val="{y}"/></c:manualLayout></c:layout><c:showSerName val="1"/></c:dLbl><c:showVal val="0"/>{more}</c:dLbls><c:cat>"#
        )
    };
    let named = r#"<c:order val="0"/><c:tx><c:v>売上</c:v></c:tx>"#;
    let series = series(0, [2, 1, 1]).replace(r#"<c:order val="0"/>"#, named);
    let place = |drawn: &str| {
        let shape = drawn.split("<p:sp>").find(|its| its.contains("売上")).unwrap();
        let off = between(shape, "<a:off ", "/>");
        ["x=\"", "y=\""].map(|its| between(off, its, "\"").parse::<f64>().unwrap() / 12_700.)
    };
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let bars = |by: [f64; 2]| {
        let series = series.replace("<c:cat>", &labels(by, ""));
        place(&rewritten(&with_chart(&format!(
            "<c:barChart>{series}{on}</c:barChart>{}",
            axes(1, 2)
        ))))
    };
    let (is, was) = (bars([0.1, 0.2]), bars([0.; 2]));
    assert!(
        (is[0] - was[0] - 96.).abs() < 0.01 && (is[1] - was[1] - 108.).abs() < 0.01,
        "{is:?} {was:?}"
    );

    // From the edge of its slice, with a line from there if the chart has those.
    let pie = |more: &str| {
        let series = series.replace("<c:cat>", &labels([0.2, 0.], more));
        rewritten(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")))
    };
    let drawn = pie(r#"<c:showLeaderLines val="1"/>"#);
    assert!((920. ..930.).contains(&place(&drawn)[0]), "{:?}", place(&drawn));
    assert_eq!(forms(&drawn).count(), 4);
    assert_eq!(forms(&pie("")).count(), 3);
}

#[test]
fn what_a_label_of_a_slice_tells_is_in_the_rows_that_powerpoint_has_it_in() {
    let said = |name: &str, own: &str, all: &str| -> Vec<String> {
        let told = r#"<c:showCatName val="1"/><c:showPercent val="1"/>"#;
        let labels = format!(
            r#"<c:dLbls><c:dLbl><c:idx val="0"/>{own}{told}</c:dLbl><c:dLbl><c:idx val="1"/><c:delete val="1"/></c:dLbl><c:dLbl><c:idx val="2"/><c:delete val="1"/></c:dLbl>{all}{told}</c:dLbls><c:cat>"#
        );
        let series = series(0, [2, 1, 1]).replace("<c:cat>", &labels).replace("東京", name);
        let drawn = rewritten(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")));
        let said = drawn.split("<a:t>").skip(1);
        let said = said.map(|its| its.split_once('<').unwrap().0.to_owned());
        said.filter(|its| its.contains('東') || its.contains('%')).collect()
    };
    assert_eq!(said("東京", "", ""), ["東京", "50%"]);
    let between = |its: &str| format!("<c:separator>{its}</c:separator>");
    assert_eq!(said("東京", "", &between("; ")), ["東京; 50%"]);
    assert_eq!(said("東京", &between(" / "), &between("; ")), ["東京 / 50%"]);
    assert_eq!(said("東京", r#"<c:showVal val="1"/>"#, ""), ["東京, 2, 50%"]);
    // One as long as this would be over the slices beside its own.
    let rows = said(&"東".repeat(60), "", "");
    assert!(rows.len() == 4 && rows[..3].concat() == "東".repeat(60), "{rows:?}");
}

#[test]
fn a_text_of_a_chart_is_in_its_box_and_in_the_lines_that_a_break_makes() {
    let looks = |color: &str| format!(r#"<c:spPr><a:solidFill><a:srgbClr val="{color}"/></a:solidFill></c:spPr>"#);
    let label = format!(r#"<c:dLbls>{}<c:showVal val="1"/></c:dLbls><c:cat>"#, looks("FF00FF"));
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let series = series(0, [1, 2, 3]).replace("<c:cat>", &label);
    let of_axis = format!(
        "<c:majorGridlines/><c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>千円</a:t></a:r></a:p></c:rich></c:tx>{}</c:title>",
        looks("00FFFF")
    );
    let axes = axes(1, 2).replace("<c:majorGridlines/>", &of_axis);
    let bars = format!("<c:barChart>{series}{on}</c:barChart>{axes}");
    let deck = changed(&with_chart(&bars), |package| {
        let chart = "/ppt/charts/chart1.xml";
        let title = format!(
            "<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>2026年度</a:t></a:r><a:br/><a:r><a:t>売上</a:t></a:r></a:p></c:rich></c:tx>{}</c:title>",
            looks("00FF00")
        );
        put(package, chart, r#"<c:autoTitleDeleted val="1"/>"#, &title);
        let legend = format!(
            r#"<c:legend><c:legendPos val="r"/>{}</c:legend><c:plotVisOnly"#,
            looks("0000FF")
        );
        put(package, chart, "<c:plotVisOnly", &legend);
    });
    let drawn = rewritten(&deck);
    for said in ["2026年度", "売上"] {
        assert!(drawn.contains(&format!("<a:t>{said}</a:t>")), "{drawn}");
    }
    for (color, count) in [("FF00FF", 3), ("00FF00", 1), ("0000FF", 1), ("00FFFF", 1)] {
        assert_eq!(drawn.matches(color).count(), count, "{color}");
    }
    // That of the title is around it, and not as wide as the chart.
    let [beside, away] = colors(deck, 1, [(452, 24), (430, 24)]);
    assert!(
        is_near(beside, [0, 255, 0]) && is_near(away, [255; 3]),
        "{beside:?} {away:?}"
    );
}

#[test]
fn a_point_of_a_line_may_look_as_no_other_does() {
    let looks = |color: &str| format!(r#"<a:solidFill><a:srgbClr val="{color}"/></a:solidFill>"#);
    let point = format!(
        r#"<c:order val="0"/><c:dPt><c:idx val="2"/><c:marker><c:symbol val="square"/><c:size val="20"/><c:spPr>{}</c:spPr></c:marker><c:spPr><a:ln w="127000">{}</a:ln></c:spPr></c:dPt>"#,
        looks("FF00FF"),
        looks("00FF00")
    );
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let series = series(0, [3, 5, 4]).replace(r#"<c:order val="0"/>"#, &point);
    let lines = format!("<c:lineChart>{series}{on}</c:lineChart>{}", axes(1, 2));
    let pixels = pixels(pdf_on_machine(&[], with_chart(&lines)), 1);
    let count = |its: [u8; 3], across: Range<usize>| {
        let of_it = pixels
            .iter()
            .enumerate()
            .filter(|(at, [blue, green, red, _])| across.contains(&(at % 960)) && is_near([*red, *green, *blue], its));
        of_it.count()
    };
    // The second of the three is in the middle, and what comes to the last one is from there.
    assert!((300..450).contains(&count([255, 0, 255], 480..960)));
    assert_eq!(count([255, 0, 255], 0..480), 0);
    assert!(count([0, 255, 0], 480..960) > 1_000);
    assert_eq!(count([0, 255, 0], 0..450), 0);
    assert!(count([0x4F, 0x81, 0xBD], 0..480) > 100);
}

// As the program that made the chart has it, but for one that tells that it has none.
#[test]
fn a_line_that_tells_nothing_of_its_points_has_a_mark_at_each_of_them() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let corners = |which: usize, marks: &str| -> usize {
        let series = series(which, [3, 5, 4]);
        let lines = format!("<c:lineChart>{series}{marks}{on}</c:lineChart>{}", axes(1, 2));
        let drawn = rewritten(&with_chart(&lines));
        let marks = forms(&drawn).filter(|its| its.matches("<a:close/>").count() == 3);
        marks.map(|its| its.matches("<a:lnTo>").count()).sum()
    };
    // Of three sides each, as that of the third series is, and of four.
    assert_eq!(corners(2, ""), 6);
    assert_eq!(corners(1, r#"<c:marker val="1"/>"#), 9);
    assert_eq!(corners(2, r#"<c:marker val="0"/>"#), 0);
}

#[test]
fn a_line_goes_where_the_chart_tells_for_a_value_that_there_is_none_of() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let steps = |told: &str| -> Option<usize> {
        let series = series(0, [3, 5, 4]).replace("<c:v>5</c:v>", "");
        let lines = format!(
            r#"<c:lineChart>{series}<c:marker val="0"/>{on}</c:lineChart>{}"#,
            axes(1, 2)
        );
        let deck = changed(&with_chart(&lines), |package| {
            let its = format!("{told}<c:plotVisOnly");
            put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &its);
        });
        let drawn = rewritten(&deck);
        let line = drawn.split("<p:sp>").find(|its| its.contains(r#"<a:ln w="28575">"#));
        line.map(|its| its.matches("<a:lnTo>").count())
    };
    assert_eq!(steps(""), None);
    assert_eq!(steps(r#"<c:dispBlanksAs val="span"/>"#), Some(1));
    assert_eq!(steps(r#"<c:dispBlanksAs val="zero"/>"#), Some(2));
    // As some write that.
    assert_eq!(steps("<c:dispBlanksAs/>"), Some(2));
}

#[test]
fn a_value_that_is_taken_as_zero_is_so_for_the_whole_chart() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let drawn = |grouping: &str, series: &str, told: &str| {
        let lines = format!(
            r#"<c:lineChart><c:grouping val="{grouping}"/>{series}<c:marker val="0"/>{on}</c:lineChart>{}"#,
            axes(1, 2)
        );
        rewritten(&changed(&with_chart(&lines), |package| {
            let its = format!(r#"<c:dispBlanksAs val="{told}"/><c:plotVisOnly"#);
            put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &its);
        }))
    };
    // On what is under it, as one that is told as 0 is.
    let empty = series(1, [2, 7, 1]).replace("<c:v>7</c:v>", "");
    let stacked = drawn("stacked", &(series(0, [3, 5, 4]) + &empty), "zero");
    let is_line = |its: &&str| its.contains(r#"<a:ln w="28575">"#);
    let second = |its: &str| {
        its.split("<a:pt ")
            .nth(2)
            .unwrap()
            .split("/>")
            .next()
            .unwrap()
            .to_owned()
    };
    let seconds: Vec<String> = stacked.split("<p:sp>").filter(is_line).map(second).collect();
    assert!(seconds.len() == 2 && seconds[0] == seconds[1], "{seconds:?}");
    // The axis has a place for it.
    let far = series(0, [97, 100, 103]).replace("<c:v>100</c:v>", "");
    let has_zero = |told: &str| drawn("standard", &far, told).contains("<a:t>0</a:t>");
    assert!(has_zero("zero") && !has_zero("gap"));
}

#[test]
fn a_radar_chart_has_no_line_to_a_value_that_there_is_none_of() {
    let steps = |series: &str, told: &str| {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let radar = format!(r#"<c:radarChart><c:radarStyle val="standard"/>{series}{on}</c:radarChart>"#);
        let deck = changed(&with_chart(&(radar + &axes(1, 2))), |package| {
            let its = format!("{told}<c:plotVisOnly");
            put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", &its);
        });
        let drawn = rewritten(&deck);
        let line = drawn.split("<p:sp>").find(|its| its.contains(r#"<a:ln w="28575">"#));
        line.map(|its| ["<a:lnTo>", "<a:close/>"].map(|step| its.matches(step).count()))
    };
    let all = series(0, [3, 5, 4]);
    let without = all.replace("<c:v>5</c:v>", "");
    assert_eq!(steps(&all, ""), Some([2, 1]));
    assert_eq!(steps(&without, ""), Some([1, 0]));
    assert_eq!(steps(&without, r#"<c:dispBlanksAs val="span"/>"#), Some([1, 1]));
    assert_eq!(steps(&without, r#"<c:dispBlanksAs val="zero"/>"#), Some([2, 1]));
}

// A line in 3D is a band: what is told as its line is only around that.
#[test]
fn a_line_in_3d_is_in_the_color_of_its_band() {
    let looks = r#"<c:order val="0"/><c:spPr><a:solidFill><a:srgbClr val="FF00FF"/></a:solidFill><a:ln><a:noFill/></a:ln></c:spPr>"#;
    let series = series(0, [3, 5, 4]).replace(r#"<c:order val="0"/>"#, looks);
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let lines = format!("<c:line3DChart>{series}{on}</c:line3DChart>{}", axes(1, 2));
    let pixels = pixels(pdf_on_machine(&[], with_chart(&lines)), 1);
    let is_it = |[blue, green, red, _]: &&[u8; 4]| is_near([*red, *green, *blue], [255, 0, 255]);
    assert!(pixels.iter().filter(is_it).count() > 300);
}

// PowerPoint 2007 writes which of its styles a chart is in, and not the colors of that.
#[test]
fn a_chart_that_tells_no_color_is_in_those_of_its_style() {
    let colors_in = |style: &str| -> Vec<String> {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let both = series(0, [1, 2, 3]) + &series(1, [1, 2, 3]);
        let deck = changed(
            &with_chart(&format!("<c:barChart>{both}{on}</c:barChart>{}", axes(1, 2))),
            |package| {
                let style = format!("{style}<c:chart>");
                put(package, "/ppt/charts/chart1.xml", "<c:chart>", &style);
            },
        );
        let drawn = rewritten(&deck);
        let bars = drawn.split("</a:custGeom><a:solidFill>").skip(1);
        bars.map(|its| its.split_once("</a:solidFill>").unwrap().0.to_owned())
            .collect()
    };
    let color = |name: &str, change: &str| format!(r#"<a:schemeClr val="{name}">{change}</a:schemeClr>"#);
    let [darker, lighter] = ["shade", "tint"].map(|its| format!(r#"<a:{its} val="76667"/>"#));
    assert_eq!(colors_in(""), [color("accent1", ""), color("accent2", "")]);
    let of_one = |name: &str| [color(name, &darker), color(name, &lighter)];
    assert_eq!(colors_in(r#"<c:style val="3"/>"#), of_one("accent1"));
    let later = r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice Requires="c14"><c14:style xmlns:c14="http://schemas.microsoft.com/office/drawing/2007/8/2/chart" val="112"/></mc:Choice><mc:Fallback><c:style val="12"/></mc:Fallback></mc:AlternateContent>"#;
    assert_eq!(colors_in(later), of_one("accent2"));
    let grey = [88_500, 55_000].map(|its| color("dk1", &format!(r#"<a:tint val="{its}"/>"#)));
    assert_eq!(colors_in(r#"<c:style val="1"/>"#), grey);
}

#[test]
fn a_bar_below_zero_may_be_of_another_color() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let fills = |inverts: &str, more: &str| -> Vec<bool> {
        let looks = format!(
            r#"<c:order val="0"/><c:spPr><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></c:spPr>{inverts}"#
        );
        let series = series(0, [3, -5, 4]).replace(r#"<c:order val="0"/>"#, &looks);
        let series = series.replace("</c:ser>", &format!("{more}</c:ser>"));
        let drawn = rewritten(&with_chart(&format!(
            "<c:barChart>{series}{on}</c:barChart>{}",
            axes(1, 2)
        )));
        ["00FF00", "FFFFFF", "FF00FF"].map(|its| drawn.contains(its)).to_vec()
    };
    let inverts = r#"<c:invertIfNegative val="1"/>"#;
    let own = r#"<c:extLst><c:ext uri="{6F2FDCE9-48DA-4B69-8628-5D25D57E5C99}"><c14:invertSolidFillFmt xmlns:c14="http://schemas.microsoft.com/office/drawing/2007/8/2/chart"><c14:spPr><a:solidFill><a:srgbClr val="FF00FF"/></a:solidFill></c14:spPr></c14:invertSolidFillFmt></c:ext></c:extLst>"#;
    assert_eq!(fills(r#"<c:invertIfNegative val="0"/>"#, own), [true, false, false]);
    assert_eq!(fills(inverts, ""), [true, true, false]);
    assert_eq!(fills(inverts, own), [true, false, true]);
}

// python-pptx writes the color of a line alone, or its dashes.
#[test]
fn a_line_of_a_chart_has_the_width_that_it_does_not_tell() {
    let copied = |its: &str, name: &str| its.replace("/>", &format!("></a:{name}>"));
    let color = r#"<a:solidFill><a:srgbClr val="FF00FF"/></a:solidFill>"#;
    let dashes = r#"<a:prstDash val="dash"/>"#;
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let looks = |its: &str| format!("<c:spPr><a:ln>{its}</a:ln></c:spPr>");
    let drawn = |of_series: &str, of_point: &str| {
        let of_series = looks(of_series);
        let of_point = format!(r#"<c:dPt><c:idx val="2"/>{}</c:dPt>"#, looks(of_point));
        let order = r#"<c:order val="0"/>"#;
        let series = series(0, [3, 5, 4]).replace(order, &[order, &of_series, &of_point].concat());
        let grid = format!("<c:majorGridlines>{}</c:majorGridlines>", looks(dashes));
        let axes = axes(1, 2).replace("<c:majorGridlines/>", &grid);
        rewritten(&with_chart(&format!("<c:lineChart>{series}{on}</c:lineChart>{axes}")))
    };
    let (its_color, its_dashes) = (copied(color, "srgbClr"), copied(dashes, "prstDash"));
    let of_theme = r#"<a:solidFill><a:schemeClr val="accent1"></a:schemeClr></a:solidFill>"#;
    for (of_series, of_point, line, own) in [
        ("", dashes, of_theme.to_owned(), format!("{of_theme}{its_dashes}")),
        (
            dashes,
            color,
            format!("{of_theme}{its_dashes}"),
            format!("{its_color}{its_dashes}"),
        ),
        (color, dashes, its_color.clone(), format!("{its_color}{its_dashes}")),
    ] {
        let drawn = drawn(of_series, of_point);
        for its in [line, own] {
            let its = format!(r#"<a:ln w="28575">{its}</a:ln>"#);
            assert_eq!(drawn.matches(&its).count(), 1, "{its} {drawn}");
        }
        // Those across from the axis.
        let mut others = drawn.split(r#"<a:ln w="9525">"#).skip(1);
        assert!(others.any(|its| its.split_once("</a:ln>").unwrap().0.ends_with(&its_dashes)));
    }
}

#[test]
fn what_is_put_on_a_chart_is_where_it_is_on_that() {
    let looks =
        r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="FF00FF"/></a:solidFill>"#;
    let shape = |way: &str, place: &str, said: &str| {
        format!(
            r#"<cdr:sp macro="" textlink=""><cdr:nvSpPr><cdr:cNvPr id="2" name=""/><cdr:cNvSpPr/></cdr:nvSpPr><cdr:spPr><a:xfrm{way}>{place}</a:xfrm>{looks}</cdr:spPr><cdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr sz="1100"/><a:t>{said}</a:t></a:r></a:p></cdr:txBody></cdr:sp>"#
        )
    };
    let nowhere = r#"<a:off x="0" y="0"/><a:ext cx="0" cy="0"/>"#;
    let group = format!(
        r#"<cdr:grpSp><cdr:nvGrpSpPr><cdr:cNvPr id="3" name=""/><cdr:cNvGrpSpPr/></cdr:nvGrpSpPr><cdr:grpSpPr><a:xfrm>{nowhere}<a:chOff x="0" y="0"/><a:chExt cx="2000" cy="1000"/></a:xfrm></cdr:grpSpPr>{}</cdr:grpSp>"#,
        shape("", r#"<a:off x="0" y="0"/><a:ext cx="1000" cy="1000"/>"#, "")
    );
    let spot = |name: &str, [x, y]: [f64; 2]| format!("<cdr:{name}><cdr:x>{x}</cdr:x><cdr:y>{y}</cdr:y></cdr:{name}>");
    let between = |from: [f64; 2], to: [f64; 2], its: &str| {
        let place = spot("from", from) + &spot("to", to);
        format!("<cdr:relSizeAnchor>{place}{its}</cdr:relSizeAnchor>")
    };
    let anchors = [
        between([0.25, 0.25], [0.5, 0.5], &shape("", nowhere, "目標")),
        // One that lies on its side is as wide as it is high there.
        between([0.6, 0.2], [0.7, 0.6], &shape(r#" rot="5400000""#, nowhere, "")),
        between([0.75, 0.5], [1., 1.], &group),
        format!(
            r#"<cdr:absSizeAnchor>{}<cdr:ext cx="1270000" cy="635000"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice Requires="a14"/><mc:Fallback>{}</mc:Fallback></mc:AlternateContent></cdr:absSizeAnchor>"#,
            spot("from", [0.1, 0.8]),
            shape("", nowhere, "")
        ),
    ];
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let bars = format!("<c:barChart>{}{on}</c:barChart>{}", series(0, [1, 2, 3]), axes(1, 2));
    let deck = changed(&with_chart(&bars), |package| {
        let (chart, drawing) = ("/ppt/charts/chart1.xml", "/ppt/drawings/drawing1.xml");
        let xml = format!(
            r#"<c:userShapes xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:cdr="http://schemas.openxmlformats.org/drawingml/2006/chartDrawing">{}</c:userShapes>"#,
            anchors.concat()
        );
        package.set_part(drawing, xml.into_bytes());
        let kind = "application/vnd.openxmlformats-officedocument.drawingml.chartshapes+xml";
        package.content_types.add_override(drawing, kind);
        let id = related(package, chart, "chartUserShapes", drawing);
        let its = format!(
            r#"<c:userShapes xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="{id}"/></c:chartSpace>"#
        );
        put(package, chart, "</c:chartSpace>", &its);
        // The last id that there can be.
        let slide = "/ppt/slides/slide2.xml";
        put(
            package,
            slide,
            r#"id="2" name="TextBox 1""#,
            r#"id="4294967295" name="TextBox 1""#,
        );
    });
    assert!(rewritten(&deck).contains("目標"));
    // The first and the last of what is in each of them, and what is beside those.
    let inside = [
        (244, 139),
        (476, 266),
        (580, 112),
        (668, 320),
        (724, 274),
        (836, 536),
        (100, 436),
        (192, 478),
    ];
    let outside = [
        (236, 139),
        (484, 266),
        (572, 112),
        (676, 320),
        (716, 274),
        (844, 536),
        (92, 436),
        (200, 478),
    ];
    let is_it = |its: [u8; 3]| is_near(its, [255, 0, 255]);
    let is = colors(deck.clone(), 1, inside).map(is_it);
    assert_eq!(is, [true; 8]);
    let is = colors(deck, 1, outside).map(is_it);
    assert_eq!(is, [false; 8]);
}

// rpptx opens no file with a smaller one.
#[test]
fn no_text_of_a_chart_is_smaller_than_a_text_can_be() {
    let pie = format!("<c:pieChart>{}</c:pieChart>", series(0, [2, 1, 1])).replace("東京", &"東京".repeat(500));
    let deck = changed(&with_chart(&pie), |package| {
        let legend = r#"<c:legend><c:legendPos val="r"/><c:txPr><a:bodyPr/><a:p><a:pPr><a:defRPr sz="200"/></a:pPr></a:p></c:txPr></c:legend><c:plotVisOnly"#;
        put(package, "/ppt/charts/chart1.xml", "<c:plotVisOnly", legend);
    });
    let drawn = rewritten(&deck);
    let sizes = drawn.split(r#" sz=""#).skip(1);
    let sizes: Vec<u32> = sizes
        .map(|its| its.split_once('"').unwrap().0.parse().unwrap())
        .collect();
    assert!(sizes.iter().all(|size| *size >= 100), "{sizes:?}");
    assert!(drawn.contains("東京東京"));
}

// As one that was made elsewhere, and is to look as it did there.
#[test]
fn a_chart_with_a_theme_of_its_own_is_in_the_colors_of_that() {
    let pie = format!(
        r#"<c:pieChart><c:varyColors val="1"/>{}<c:firstSliceAng val="0"/></c:pieChart>"#,
        series(0, [2, 1, 1])
    );
    let deck = changed(&with_chart(&pie), |package| {
        let (chart, theme) = ("/ppt/charts/chart1.xml", "/ppt/theme/themeOverride1.xml");
        let xml = r#"<a:themeOverride xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:clrScheme name="Office"><a:dk1><a:srgbClr val="112233"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:accent1><a:srgbClr val="FF00FF"/></a:accent1></a:clrScheme></a:themeOverride>"#;
        package.set_part(theme, xml.as_bytes().to_vec());
        let kind = "application/vnd.openxmlformats-officedocument.themeOverride+xml";
        package.content_types.add_override(theme, kind);
        related(package, chart, "themeOverride", theme);
        let its = r#"<c:clrMapOvr bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><c:chart>"#;
        put(package, chart, "<c:chart>", its);
    });
    // The second one is of a color that this theme does not have.
    let is = colors(deck, 1, [(600, 270), (400, 350)]);
    assert!(
        is_near(is[0], [255, 0, 255]) && is_near(is[1], [0xC0, 0x50, 0x4D]),
        "{is:?}"
    );
}

#[test]
fn a_series_of_a_radar_chart_without_a_value_is_not_drawn() {
    let drawn = |series: &str| {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let radar = format!(r#"<c:radarChart><c:radarStyle val="filled"/>{series}{on}</c:radarChart>"#);
        rewritten(&with_chart(&(radar + &axes(1, 2))))
            .matches("<a:custGeom>")
            .count()
    };
    let one = series(0, [3, 5, 4]);
    let values = ["3", "5", "4"].map(|its| format!("<c:v>{its}</c:v>"));
    let empty = values
        .iter()
        .fold(series(1, [3, 5, 4]), |series, its| series.replace(its, ""));
    assert_eq!(drawn(&(one.clone() + &empty)), drawn(&one));
}

#[test]
fn a_pie_is_of_the_series_that_comes_first_and_names_all_of_its_slices() {
    let of = |at: usize, order: usize| {
        let from = format!(r#"<c:order val="{at}"/>"#);
        series(at, [2, 1, 1]).replace(&from, &format!(r#"<c:order val="{order}"/>"#))
    };
    let pie = format!(
        r#"<c:pieChart><c:varyColors val="0"/>{}{}</c:pieChart>"#,
        of(0, 1),
        of(1, 0)
    );
    let deck = changed(&with_chart(&pie), |package| {
        put(
            package,
            "/ppt/charts/chart1.xml",
            "<c:plotVisOnly",
            "<c:legend/><c:plotVisOnly",
        );
    });
    let drawn = rewritten(&deck);
    assert!(drawn.contains("accent2") && !drawn.contains("accent1"), "{drawn}");
    let is_told = ["東京", "大阪", "名古屋", "系列1"].map(|its| drawn.contains(&format!("<a:t>{its}</a:t>")));
    assert_eq!(is_told, [true, true, true, false]);
}

#[test]
fn the_points_of_two_charts_on_the_same_axes_are_along_the_same_numbers() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let points = |at: usize, along: [&str; 3]| {
        let series = series(at, [3, 5, 4])
            .replace("c:val>", "c:yVal>")
            .replace("c:cat>", "c:xVal>")
            .replace("strRef>", "numRef>")
            .replace("strCache>", "numCache>");
        let names = ["東京", "大阪", "名古屋"].into_iter().zip(along);
        let series = names.fold(series, |series, (name, its)| series.replace(name, its));
        format!("<c:scatterChart>{series}{on}</c:scatterChart>")
    };
    let of_numbers = axes(1, 2).replace("catAx", "valAx");
    let both = points(0, ["1", "2", "3"]) + &points(1, ["4", "5", "6"]) + &of_numbers;
    let drawn = rewritten(&with_chart(&both));
    let is_line = |its: &&str| its.matches("<a:lnTo>").count() == 2 && its.matches("<a:moveTo>").count() == 1;
    let lines = forms(&drawn).filter(is_line);
    let across: Vec<f64> = lines
        .flat_map(|its| its.split(r#"<a:pt x=""#).skip(1))
        .map(|its| its.split('"').next().unwrap().parse().unwrap())
        .collect();
    assert!(across.len() == 6 && across.is_sorted(), "{across:?}");
}

// The areas under a line, say, may leave them to that.
#[test]
fn the_names_along_a_chart_are_of_the_first_of_its_kinds_that_has_them() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let areas = series(0, [30, 50, 40]);
    let (before, after) = (areas.find("<c:cat>").unwrap(), areas.find("<c:val>").unwrap());
    let areas = [&areas[..before], &areas[after..]].concat();
    let lines = series(1, [20, 40, 30]);
    let drawn = rewritten(&with_chart(&format!(
        "<c:areaChart>{areas}{on}</c:areaChart><c:lineChart>{lines}{on}</c:lineChart>{}",
        axes(1, 2)
    )));
    let is_told = ["東京", "名古屋", "1"].map(|its| drawn.contains(&format!("<a:t>{its}</a:t>")));
    assert_eq!(is_told, [true, true, false], "{drawn}");
}

#[test]
fn the_days_of_a_chart_are_counted_from_where_its_table_counts_them() {
    let days = series(0, [1, 2, 3])
        .replace("strRef>", "numRef>")
        .replace("strCache>", "numCache>")
        .replacen("<c:ptCount", "<c:formatCode>yyyy/m/d</c:formatCode><c:ptCount", 1)
        .replace("東京", "44895");
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let bars = format!("<c:barChart>{days}{on}</c:barChart>{}", axes(1, 2));
    let deck = with_chart(&bars);
    assert!(rewritten(&deck).contains("2022/11/30"));
    let from_1904 = changed(&deck, |package| {
        let its = r#"<c:date1904 val="1"/><c:chart>"#;
        put(package, "/ppt/charts/chart1.xml", "<c:chart>", its);
    });
    assert!(rewritten(&from_1904).contains("2026/12/1"));
    // How long something takes is counted from nothing.
    let long = changed(&from_1904, |package| {
        put(package, "/ppt/charts/chart1.xml", "yyyy/m/d", "[h]:mm");
        put(package, "/ppt/charts/chart1.xml", "44895", "1.5");
    });
    assert!(rewritten(&long).contains("<a:t>36:00</a:t>"));
}

#[test]
fn what_is_along_an_axis_of_days_is_by_its_day() {
    let of_days = |days: [&str; 3]| {
        let series = series(0, [1, 3, 2])
            .replace("strRef>", "numRef>")
            .replace("strCache>", "numCache>")
            .replacen("<c:ptCount", "<c:formatCode>yyyy/m/d</c:formatCode><c:ptCount", 1);
        let names = ["東京", "大阪", "名古屋"].into_iter().zip(days);
        names.fold(series, |series, (name, day)| series.replace(name, day))
    };
    let drawn = |plots: &[(&str, &str)]| {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let plots = plots
            .iter()
            .map(|(kind, series)| format!("<c:{kind}>{series}{on}</c:{kind}>"));
        let axes = axes(1, 2).replace("catAx>", "dateAx>");
        rewritten(&with_chart(&(plots.collect::<String>() + &axes)))
    };
    let across = |drawn: &str| -> Vec<f64> {
        let is_line = |its: &&str| its.matches("<a:lnTo>").count() == 2 && its.matches("<a:moveTo>").count() == 1;
        let line = forms(drawn).find(is_line).unwrap();
        let across = line.split(r#"<a:pt x=""#).skip(1);
        across
            .map(|its| its.split('"').next().unwrap().parse().unwrap())
            .collect()
    };
    // A line goes from one day to the next, whatever order the table has them in.
    let line = drawn(&[("lineChart", &of_days(["46003", "46001", "46002"]))]);
    let its = across(&line);
    assert!(its.len() == 3 && its.is_sorted(), "{its:?}");
    // One that does not tell its days is by those of the bars on the same axis.
    let days = of_days(["46001", "46002", "46005"]);
    let (before, after) = (days.find("<c:cat>").unwrap(), days.find("<c:val>").unwrap());
    let without = [&days[..before], &days[after..]].concat();
    let its = across(&drawn(&[("barChart", &days), ("lineChart", &without)]));
    assert!(((its[1] - its[0]) * 4. - (its[2] - its[0])).abs() < 100., "{its:?}");
    // A bar is as wide as a day has room for, and not as the second between two of them has.
    let bars = drawn(&[("barChart", &of_days(["46001.5", "46001.50001", "46002"]))]);
    let is_bars = |its: &str| its.matches("<a:path ").count() == 3;
    assert!(forms(&bars).any(is_bars), "{bars}");
    // Of two days next to one another, one is told, and so is one far from both.
    let told = drawn(&[("barChart", &of_days(["46001", "46002", "46300"]))]);
    let is_told = ["2025/12/10", "2025/12/11", "2026/10/5"].map(|day| told.contains(&format!("<a:t>{day}</a:t>")));
    assert_eq!(is_told, [true, false, true]);
    // A row of the table with nothing in it is of no day: nothing goes there.
    let longer = days.replace(r#"<c:ptCount val="3"/>"#, r#"<c:ptCount val="5"/>"#);
    // Nor is it a zero that the axis has a place for.
    let far = |its: &str| {
        (1..=3).fold(its.to_owned(), |its, at| {
            its.replace(&format!("<c:v>{at}<"), &format!("<c:v>3{at}<"))
        })
    };
    for kind in ["lineChart", "areaChart", "barChart"] {
        assert!(drawn(&[(kind, &longer)]) == drawn(&[(kind, &days)]), "{kind}");
        assert!(
            drawn(&[(kind, &far(&longer))]) == drawn(&[(kind, &far(&days))]),
            "{kind}"
        );
    }
    // The bar of the only one there is, is as wide as that.
    let mut one = of_days(["46001", "46002", "46005"]);
    for (at, day, value) in [(0, 46_001, 1), (2, 46_005, 2)] {
        for its in [day, value] {
            let point = format!(r#"<c:pt idx="{at}"><c:v>{its}</c:v></c:pt>"#);
            assert!(one.contains(&point));
            one = one.replace(&point, "");
        }
    }
    let bar = drawn(&[("barChart", &one)]);
    let is_bar = |its: &&str| its.matches("<a:lnTo>").count() == 3 && its.matches("<a:moveTo>").count() == 1;
    let points = forms(&bar).find(is_bar).unwrap().split(r#"<a:pt x=""#).skip(1);
    let points: Vec<f64> = points
        .map(|its| its.split('"').next().unwrap().parse().unwrap())
        .collect();
    assert!((points[1] - points[0]).abs() > 300. * 12_700., "{points:?}");
    assert!(bar.contains("<a:t>2025/12/11</a:t>"), "{bar}");
}

#[test]
fn a_number_of_a_chart_is_written_as_the_cell_that_it_is_of_shows_it() {
    let series = series(0, [1, 25, 3])
        .replace("strRef>", "numRef>")
        .replace("strCache>", "numCache>")
        .replace("<c:cat>", r#"<c:dLbls><c:showVal val="1"/></c:dLbls><c:cat>"#)
        .replace(
            r#"<c:pt idx="0"><c:v>東京"#,
            r#"<c:pt idx="0" formatCode="yyyy/m/d"><c:v>46357"#,
        )
        .replace(
            r#"<c:pt idx="1"><c:v>25"#,
            r#"<c:pt idx="1" formatCode="0&quot;件&quot;"><c:v>25"#,
        );
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let bars = format!("<c:barChart>{series}{on}</c:barChart>{}", axes(1, 2));
    let drawn = rewritten(&with_chart(&bars));
    assert!(
        drawn.contains("<a:t>2026/12/1</a:t>") && drawn.contains("<a:t>25件</a:t>"),
        "{drawn}"
    );
}

// With 「百万円」 by them, those that are not would be read as a million times what they are.
#[test]
fn the_values_of_a_chart_are_told_in_the_unit_of_their_axis() {
    let labels = r#"<c:dLbls><c:showVal val="1"/></c:dLbls><c:cat>"#;
    let series = series(0, [2_000_000, 7_300_000, 4_000_000]).replace("<c:cat>", labels);
    let unit = r#"<c:dispUnits><c:builtInUnit val="millions"/><c:dispUnitsLbl/></c:dispUnits></c:valAx>"#;
    let axes = axes(1, 2).replace("</c:valAx>", unit);
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let said = |kind: &str| -> Vec<String> {
        let drawn = rewritten(&with_chart(&format!("<c:{kind}>{series}{on}</c:{kind}>{axes}")));
        let said = drawn.split("<a:t>").skip(1);
        said.map(|its| its.split_once('<').unwrap().0.to_owned()).collect()
    };
    assert!(said("barChart").contains(&"7.3".to_owned()));
    for kind in ["barChart", "radarChart"] {
        let said = said(kind);
        assert!(said.contains(&"百万".to_owned()), "{said:?}");
        assert!(said.iter().all(|its| !its.ends_with("000")), "{said:?}");
    }
}

// Of the quarters of two years, say: 「Q1」 alone tells nothing of which.
#[test]
fn what_the_names_along_a_chart_are_of_is_told_by_the_first_of_them() {
    // The second year is from `later` on.
    let series = |later: usize| {
        let years = format!(
            r#"</c:lvl><c:lvl><c:pt idx="0"><c:v>2025年</c:v></c:pt><c:pt idx="{later}"><c:v>2026年</c:v></c:pt></c:lvl></c:multiLvlStrCache>"#
        );
        series(0, [1, 2, 3])
            .replace("strRef>", "multiLvlStrRef>")
            .replace(
                r#"<c:strCache><c:ptCount val="3"/>"#,
                r#"<c:multiLvlStrCache><c:ptCount val="3"/><c:lvl>"#,
            )
            .replace("</c:strCache>", &years)
    };
    let bars = |later: usize, skipped: &str| {
        let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let axes = axes(1, 2).replace("</c:catAx>", &format!("{skipped}</c:catAx>"));
        format!("<c:barChart>{}{on}</c:barChart>{axes}", series(later))
    };
    // A pie has them one by one.
    let told = r#"<c:dLbls><c:showCatName val="1"/></c:dLbls><c:cat>"#;
    let pie = format!("<c:pieChart>{}</c:pieChart>", series(2).replace("<c:cat>", told));
    for (plots, names) in [
        (bars(2, ""), ["2025年 東京", "大阪", "2026年 名古屋"].as_slice()),
        // The one that the second year begins with is left out.
        (
            bars(1, r#"<c:tickLblSkip val="2"/>"#),
            ["2025年 東京", "2026年 名古屋"].as_slice(),
        ),
        (pie, ["2025年 東京", "2025年 大阪", "2026年 名古屋"].as_slice()),
    ] {
        let drawn = rewritten(&with_chart(&plots));
        for name in names {
            assert!(drawn.contains(&format!("<a:t>{name}</a:t>")), "{name}: {drawn}");
        }
    }
}

// As python-pptx has them: it is only where the shares are told too that 「%」 is of those.
#[test]
fn the_value_of_a_slice_is_told_in_the_format_of_its_label() {
    let told = r#"<c:dLbls><c:numFmt formatCode="0&quot;%&quot;" sourceLinked="0"/><c:showVal val="1"/><c:showPercent val="0"/></c:dLbls><c:cat>"#;
    let series = series(0, [45, 35, 20]).replace("<c:cat>", told);
    let drawn = rewritten(&with_chart(&format!("<c:pieChart>{series}</c:pieChart>")));
    for said in ["45%", "35%", "20%"] {
        assert!(drawn.contains(&format!("<a:t>{said}</a:t>")), "{drawn}");
    }
}

// As python-pptx has an axis that is hidden, and bars that are each of a color.
#[test]
fn what_a_chart_has_without_saying_whether_it_does_is_on() {
    let on = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let axes = axes(1, 2).replace(r#"<c:delete val="0"/>"#, "<c:delete/>");
    let bars = format!(
        "<c:barChart><c:varyColors/>{}{on}</c:barChart>{axes}",
        series(0, [1, 1, 1])
    );
    let deck = with_chart(&bars);
    assert!(!rewritten(&deck).contains("<a:t>東京</a:t>"));
    let is = colors(deck, 1, [160, 480, 800].map(|x| (x, 400)));
    for (is, its) in is
        .into_iter()
        .zip([[0x4F, 0x81, 0xBD], [0xC0, 0x50, 0x4D], [0x9B, 0xBB, 0x59]])
    {
        assert!(is_near(is, its), "{is:?} {its:?}");
    }
}

// A theme has 「游ゴシック Light」, say, where a text has 「Yu Gothic Light」.
#[test]
fn a_font_goes_by_each_of_the_names_that_a_deck_has_for_it() {
    let [font, _] = office::own_font(LAST_RESORT);
    let names = [
        (1, "Test Light"),
        (1, "Test Thin"),
        (6, "Test-Light"),
        (16, "Test"),
        (17, "Light"),
    ];
    let light = [office::with_names(&font, &names)];
    let parts = slide_of(r#"<a:latin typeface="Test Light"/><a:latin typeface="Test Thin"/>"#);
    let fonts = on_machine(&light, |machine| fonts(&parts, &Pictures::default(), &machine));
    for name in ["Test Light", "Test Thin"] {
        assert!(fonts.iter().any(|(its, _)| its == name), "{name}");
    }
}
