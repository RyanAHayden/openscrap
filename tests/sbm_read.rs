//! The project XML reader, on hand-written fixtures shaped like the notes in
//! `research/content-formats.md` (no file of the original's is used).

use openscrap::model::Rgba;
use openscrap::sbm::{self, ObjectType};

/// Encodes `text` as ISO-8859-1 with CRLF line ends, as the original writes.
fn latin1_crlf(text: &str) -> Vec<u8> {
    text.replace('\n', "\r\n")
        .chars()
        .map(|c| u8::try_from(u32::from(c)).expect("fixture is Latin-1"))
        .collect()
}

const TEMPLATE: &str = r#"<?xml version="1.0" encoding="iso-8859-1"?><DocumentData>
<ProductVersion>0.2.2.5</ProductVersion>
<ProductID>{00000000-1111-2222-3333-444444444444}</ProductID>
<IRProductName>Scrapbook MAX! 2.0</IRProductName>
<ProductType>Commercial</ProductType>
<ProjectInfo>
<AudioBGMusic>
<ShuffleMode>1</ShuffleMode>
<Tracks/>
</AudioBGMusic>
<TemplateName>C:\Program Files\Scrapbook MAX! 2.0\Templates\Test Café.sm2t</TemplateName>
<Tags>Summer,  Beach , Family,</Tags>
</ProjectInfo>
<Page Name="Page 1" Width="2400" Height="2400" Thumbnail="">
<PageSizeData>
<Height>12.000000</Height>
<Width>12.000000</Width>
<Resolution>200.000000</Resolution>
<ResolutionUnit>0</ResolutionUnit>
<HeightWidthUnit>1</HeightWidthUnit>
</PageSizeData>
<Background Color="ff8000c0" ShowImage="1" TileImage="0" ImageFile="AutoPlay\Images\Sand.jpg" ImageAlpha="200"/>
<GlobalShadow Enabled="1" Angle="0.5" Distance="12" BlurRadius="6" Color="000000bf"/>
<Object Type="3" Name="Photo1" Locked="0" Pinned="1" GlobalShadowEnabled="1">
<Shadow Enabled="0" Angle="0.5" Distance="12" BlurRadius="6" Color="00000080"/>
<Image Type="0" File="" Alpha="255" ApplyShape="1" InvertShape="0" ShapeFile="AutoPlay\Images\heart.png">
<Transforms FlipX="1" FlipY="0" BGColor="00000000" SourceWidth="0" SourceHeight="0">
<Preadjust Zoom="1.5" OffsetX="-3" OffsetY="4" PatternScaleX="1" PatternScaleY="1">
<Matrix sx="1.5" shy="0" shx="0" sy="1.5" tx="-3" ty="4"/>
</Preadjust>
<CropTransform ScaleX="0.5" ScaleY="0.25">
<Matrix sx="0.5" shy="0" shx="0" sy="0.25" tx="10" ty="20"/>
</CropTransform>
</Transforms>
</Image>
<AdjustColor Enabled="0" Hue="0" RelativeHue="1" Saturation="0" RelativeSaturation="1" Lightness="0"/>
<InteractiveRectangle>
<Points>
<Point x="100" y="200"/>
<Point x="900" y="200"/>
<Point x="900" y="800"/>
<Point x="2.5e-014" y="800"/>
</Points>
<Handles/>
<Segments Closed="1"/>
<RectangleSettings AspectRatio="1.333333333333333" MaintainAspectRatio="1"/>
</InteractiveRectangle>
</Object>
<Object Type="3" Name="Embellishment1" Locked="1" Pinned="0" GlobalShadowEnabled="0">
<Shadow Enabled="1" Angle="0.5" Distance="12" BlurRadius="6" Color="000000bf"/>
<Image Type="2" File="AutoPlay\Images\Shell 01.png" Alpha="128" ApplyShape="0" InvertShape="0" ShapeFile="">
<Transforms FlipX="0" FlipY="0" BGColor="00000000" SourceWidth="400" SourceHeight="300">
<Preadjust Zoom="1" OffsetX="0" OffsetY="0" PatternScaleX="1" PatternScaleY="1">
<Matrix sx="1" shy="0" shx="0" sy="1" tx="0" ty="0"/>
</Preadjust>
<CropTransform ScaleX="1" ScaleY="1">
<Matrix sx="1" shy="0" shx="0" sy="1" tx="0" ty="0"/>
</CropTransform>
</Transforms>
</Image>
<InteractiveRectangle>
<Points>
<Point x="1200" y="1200"/>
<Point x="1600" y="1200"/>
<Point x="1600" y="1500"/>
<Point x="1200" y="1500"/>
</Points>
<Handles/>
<Segments Closed="1"/>
<RectangleSettings AspectRatio="1.333333333333333" MaintainAspectRatio="1"/>
</InteractiveRectangle>
</Object>
<Object Type="6" Name="Ribbon Text1" Locked="0" Pinned="0" GlobalShadowEnabled="1">
<Shadow Enabled="1" Angle="0.5" Distance="12" BlurRadius="6" Color="000000bf"/>
<Fill ColorOne="800080ff" ColorTwo="0000ffff" FillStyle="0" PatternImage=""/>
<InteractiveBendableText Text="Fun &amp; Sun" Spacing="1" DistBelowPath="-3">
<Font Typeface="Arial" Height="100" Width="0" Weight="400"/>
<InteractiveSmoothedPolyline Closed="0">
<InteractivePolyline>
<Points>
<Point x="10" y="20"/>
<Point x="30" y="40"/>
<Point x="50" y="20"/>
</Points>
<Handles/>
<Segments/>
</InteractivePolyline>
<SmoothedPolyline Smoothness="1"/>
</InteractiveSmoothedPolyline>
</InteractiveBendableText>
</Object>
<Object Type="2" Name="Journal Text1" Locked="0" Pinned="0" GlobalShadowEnabled="1">
<Shadow Enabled="0" Angle="0.5" Distance="12" BlurRadius="6" Color="000000bf"/>
<Text>Our day at the beach &lt;3
Second line, café.</Text>
<Fill ColorOne="000000ff" ColorTwo="0000ffff" FillStyle="0" PatternImage=""/>
<Alignment Align="0"/>
<Spacing CharacterSpacing="1" LineSpacing="1.2"/>
<InteractiveRectangle>
<Points>
<Point x="1500" y="1600"/>
<Point x="2200" y="1600"/>
<Point x="2200" y="1900"/>
<Point x="1500" y="1900"/>
</Points>
<Handles/>
<Segments Closed="1"/>
<RectangleSettings AspectRatio="2.333333333333333"/>
</InteractiveRectangle>
<Font Typeface="Arial" Height="70" Width="0" Weight="400"/>
</Object>
</Page>
<Page Name="Page 2" Width="1600" Height="1600" Thumbnail="">
<PageSizeData>
<Height>8.000000</Height>
<Width>8.000000</Width>
<Resolution>200.000000</Resolution>
<ResolutionUnit>0</ResolutionUnit>
<HeightWidthUnit>1</HeightWidthUnit>
</PageSizeData>
<Background Color="ffffffff" ShowImage="0" TileImage="1" ImageFile="" ImageAlpha="255"/>
<Shadow Enabled="0" Angle="1" Distance="5" BlurRadius="2" Color="11223344"/>
</Page>
</DocumentData>
"#;

/// Like the Blank template: no declaration, lowercase `<tags/>`, page `<Shadow>`.
const BLANK: &str = r#"<DocumentData>
<ProductVersion>2.0.0.0</ProductVersion>
<ProductID>{00000000-1111-2222-3333-444444444444}</ProductID>
<IRProductName>Scrapbook MAX! 2.0</IRProductName>
<ProductType>Commercial</ProductType>
<ProjectInfo>
<AudioBGMusic>
<ShuffleMode>0</ShuffleMode>
<Tracks/>
</AudioBGMusic>
<TemplateName>C:\Templates\Blank.sm2t</TemplateName>
<tags/>
</ProjectInfo>
<PublishLocations>
<Location Type="0" Path="C:\Users\Someone\Pictures"/>
</PublishLocations>
<MasterPipelineSettings MiterLimit="4" StrokeWidth="1"/>
<Page Name="Page 1" Width="1600" Height="1600" Thumbnail="">
<PageSizeData>
<Height>8.000000</Height>
<Width>8.000000</Width>
<Resolution>200.000000</Resolution>
<ResolutionUnit>0</ResolutionUnit>
<HeightWidthUnit>1</HeightWidthUnit>
</PageSizeData>
<Background Color="ffffffff" ShowImage="0" TileImage="0" ImageFile="" ImageAlpha="255"/>
<Shadow Enabled="1" Angle="7" Distance="10" BlurRadius="8" Color="000000bf"/>
</Page>
</DocumentData>
"#;

#[test]
fn reads_document_header_and_project_info() {
    let doc = sbm::read(&latin1_crlf(TEMPLATE)).unwrap();
    assert_eq!(doc.product_version, "0.2.2.5");
    assert_eq!(doc.product_id, "{00000000-1111-2222-3333-444444444444}");
    assert_eq!(doc.product_name, "Scrapbook MAX! 2.0");
    assert_eq!(doc.product_type, "Commercial");
    let info = &doc.project_info;
    assert_eq!(info.shuffle_mode, 1);
    assert!(info.tracks.is_empty());
    // The 0xE9 byte is read as ISO-8859-1 'é'.
    assert_eq!(info.template_name, r"C:\Program Files\Scrapbook MAX! 2.0\Templates\Test Café.sm2t");
    assert_eq!(info.tags, ["Summer", "Beach", "Family"]);
    assert_eq!(doc.pages.len(), 2);
}

#[test]
fn reads_page_size_background_and_shadow() {
    let doc = sbm::read(&latin1_crlf(TEMPLATE)).unwrap();
    let page = &doc.pages[0];
    assert_eq!(page.name, "Page 1");
    assert_eq!((page.width_px, page.height_px), (2400.0, 2400.0));
    assert_eq!(page.thumbnail, "");
    assert_eq!((page.size.width, page.size.height), (12.0, 12.0));
    assert_eq!(page.size.resolution, 200.0);
    assert_eq!((page.size.resolution_unit, page.size.height_width_unit), (0, 1));

    let bg = &page.background;
    assert_eq!(bg.color, Rgba { r: 0xff, g: 0x80, b: 0x00, a: 0xc0 });
    assert!(bg.show_image);
    assert!(!bg.tile_image);
    assert_eq!(bg.image_file, r"AutoPlay\Images\Sand.jpg");
    assert_eq!(bg.image_alpha, 200);

    // A template's page shadow is <GlobalShadow>.
    assert!(page.shadow.enabled);
    assert_eq!(page.shadow.angle, 0.5);
    assert_eq!(page.shadow.distance, 12.0);
    assert_eq!(page.shadow.blur_radius, 6.0);
    assert_eq!(page.shadow.color, Rgba { r: 0, g: 0, b: 0, a: 0xbf });

    // A project's page shadow is <Shadow>.
    let page2 = &doc.pages[1];
    assert!(page2.objects.is_empty());
    assert!(page2.background.tile_image);
    assert_eq!(page2.shadow.color, Rgba { r: 0x11, g: 0x22, b: 0x33, a: 0x44 });
    assert_eq!(page2.shadow.distance, 5.0);
}

#[test]
fn reads_objects_in_file_order_with_their_types() {
    let doc = sbm::read(&latin1_crlf(TEMPLATE)).unwrap();
    let kinds: Vec<_> = doc.pages[0].objects.iter().map(|o| (o.kind, o.name.as_str())).collect();
    assert_eq!(
        kinds,
        [
            (ObjectType::Picture, "Photo1"),
            (ObjectType::Picture, "Embellishment1"),
            (ObjectType::RibbonText, "Ribbon Text1"),
            (ObjectType::JournalText, "Journal Text1"),
        ]
    );
    assert_eq!(ObjectType::from_code(9), ObjectType::Other(9));
    assert_eq!(ObjectType::Other(9).code(), 9);
}

#[test]
fn reads_an_empty_photo_frame() {
    let doc = sbm::read(&latin1_crlf(TEMPLATE)).unwrap();
    let frame = &doc.pages[0].objects[0];
    assert!(!frame.locked);
    assert!(frame.pinned);
    assert!(frame.global_shadow_enabled);
    let shadow = frame.shadow.unwrap();
    assert!(!shadow.enabled);
    assert_eq!(shadow.color.a, 0x80);

    let image = frame.image.as_ref().unwrap();
    assert_eq!(image.kind, 0);
    assert_eq!(image.file, "");
    assert_eq!(image.alpha, 255);
    assert!(image.apply_shape);
    assert!(!image.invert_shape);
    assert_eq!(image.shape_file, r"AutoPlay\Images\heart.png");

    let t = image.transforms.as_ref().unwrap();
    assert!(t.flip_x);
    assert!(!t.flip_y);
    assert_eq!(t.bg_color, Rgba { r: 0, g: 0, b: 0, a: 0 });
    assert_eq!((t.source_width, t.source_height), (0.0, 0.0));
    assert_eq!(t.preadjust.zoom, 1.5);
    assert_eq!((t.preadjust.offset_x, t.preadjust.offset_y), (-3.0, 4.0));
    let m = t.preadjust.matrix;
    assert_eq!((m.sx, m.shy, m.shx, m.sy, m.tx, m.ty), (1.5, 0.0, 0.0, 1.5, -3.0, 4.0));
    assert_eq!((t.crop.scale_x, t.crop.scale_y), (0.5, 0.25));
    let c = t.crop.matrix;
    assert_eq!((c.sx, c.sy, c.tx, c.ty), (0.5, 0.25, 10.0, 20.0));

    let rect = frame.rectangle.as_ref().unwrap();
    assert_eq!(
        rect.corners().unwrap(),
        [(100.0, 200.0), (900.0, 200.0), (900.0, 800.0), (2.5e-14, 800.0)]
    );
    assert!(rect.closed);
    assert!((rect.aspect_ratio.unwrap() - 4.0 / 3.0).abs() < 1e-12);
    assert!(rect.maintain_aspect_ratio);
}

#[test]
fn reads_an_embellishment() {
    let doc = sbm::read(&latin1_crlf(TEMPLATE)).unwrap();
    let emb = &doc.pages[0].objects[1];
    assert!(emb.locked);
    assert!(!emb.global_shadow_enabled);
    let image = emb.image.as_ref().unwrap();
    assert_eq!(image.kind, 2);
    assert_eq!(image.file, r"AutoPlay\Images\Shell 01.png");
    assert_eq!(image.alpha, 128);
    let t = image.transforms.as_ref().unwrap();
    assert_eq!((t.source_width, t.source_height), (400.0, 300.0));
    assert_eq!(t.preadjust.matrix, sbm::Matrix::IDENTITY);
    assert_eq!(emb.rectangle.as_ref().unwrap().points.len(), 4);
}

#[test]
fn reads_text_objects() {
    let doc = sbm::read(&latin1_crlf(TEMPLATE)).unwrap();
    let ribbon = &doc.pages[0].objects[2];
    assert_eq!(ribbon.text.as_deref(), Some("Fun & Sun"));
    assert!(ribbon.image.is_none());
    assert!(ribbon.rectangle.is_none());
    // What is not modelled yet is still in the object's tree.
    let font = ribbon.element.child("InteractiveBendableText").unwrap().child("Font").unwrap();
    assert_eq!(font.attr("Typeface"), Some("Arial"));

    let journal = &doc.pages[0].objects[3];
    // Entities resolved, CRLF read as LF, Latin-1 decoded.
    assert_eq!(journal.text.as_deref(), Some("Our day at the beach <3\nSecond line, café."));
    let rect = journal.rectangle.as_ref().unwrap();
    assert_eq!(rect.points[0], (1500.0, 1600.0));
    // Journal text's RectangleSettings has no MaintainAspectRatio.
    assert!(!rect.maintain_aspect_ratio);
    assert!(rect.aspect_ratio.is_some());
}

#[test]
fn accepts_lowercase_tags_and_no_declaration() {
    let doc = sbm::read(&latin1_crlf(BLANK)).unwrap();
    assert!(doc.project_info.tags.is_empty());
    assert_eq!(doc.project_info.template_name, r"C:\Templates\Blank.sm2t");
    let page = &doc.pages[0];
    assert_eq!((page.width_px, page.size.width), (1600.0, 8.0));
    assert!(page.shadow.enabled);
    assert_eq!(page.shadow.angle, 7.0);

    let lower = BLANK.replace("<tags/>", "<tags>Travel, Paris</tags>");
    let doc = sbm::read(&latin1_crlf(&lower)).unwrap();
    assert_eq!(doc.project_info.tags, ["Travel", "Paris"]);
}

#[test]
fn also_reads_lf_only_text() {
    let doc = sbm::read(BLANK.as_bytes()).unwrap();
    assert_eq!(doc.pages.len(), 1);
}

#[test]
fn rejects_broken_files() {
    let wrong_root = sbm::read(b"<Project></Project>").unwrap_err();
    assert!(wrong_root.message.contains("DocumentData"), "{wrong_root}");

    let unclosed =
        sbm::read(&latin1_crlf("<DocumentData>\n<Page Name=\"x\">\n</DocumentData>")).unwrap_err();
    assert_eq!(unclosed.line, Some(3), "{unclosed}");

    let bad_colour = BLANK.replace("Color=\"ffffffff\"", "Color=\"white\"");
    assert!(sbm::read(bad_colour.as_bytes()).is_err());

    let bad_number = BLANK.replace("<Width>8.000000</Width>", "<Width>eight</Width>");
    assert!(sbm::read(bad_number.as_bytes()).is_err());

    let no_size = BLANK.replace("<PageSizeData>", "<Other>").replace("</PageSizeData>", "</Other>");
    assert!(sbm::read(no_size.as_bytes()).is_err());
}

#[test]
fn parses_generic_xml() {
    let root = sbm::parse_xml(
        b"<?xml version=\"1.0\"?>\r\n<!-- note -->\r\n<a k='v &#233;&#x41;'><b/><![CDATA[<raw>]]><b n=\"2\"/></a>\r\n",
    )
    .unwrap();
    assert_eq!(root.name, "a");
    assert_eq!(root.attr("k"), Some("v éA"));
    assert_eq!(root.children_named("b").count(), 2);
    assert_eq!(root.children[1].attr("n"), Some("2"));
    assert_eq!(root.text, "<raw>");
    assert_eq!(sbm::parse_color("0000ffff").unwrap(), Rgba { r: 0, g: 0, b: 255, a: 255 });
}

/// The real template pages from the user's install, when they were dumped to
/// the git-ignored `context/` (see `research/content-formats.md`). Skipped
/// where they are absent, so the gate does not need the original.
#[test]
fn reads_the_installed_templates_when_present() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3");
    for (dir, pages, tags, objects) in [("blank", 1, 0, 0), ("crafty", 5, 3, 85)] {
        let path = root.join(dir).join("_sbm_template.sbm");
        if !path.exists() {
            eprintln!("skipped: {} not here", path.display());
            continue;
        }
        let doc = sbm::read_file(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(doc.pages.len(), pages, "{dir}");
        assert_eq!(doc.project_info.tags.len(), tags, "{dir}");
        let count: usize = doc.pages.iter().map(|p| p.objects.len()).sum();
        assert_eq!(count, objects, "{dir}");
        for page in &doc.pages {
            for obj in &page.objects {
                if obj.kind != ObjectType::RibbonText {
                    let rect = obj.rectangle.as_ref().expect("a framed object has a rectangle");
                    assert!(rect.corners().is_some(), "{dir} {}", obj.name);
                }
            }
        }
    }
}

/// A saved project's `<ImageTransforms>` and eraser fields, and a page sized in
/// centimetres (after R2 and R12's samples), so the gate covers them without
/// the original's files.
#[test]
fn reads_saved_project_pictures_and_metric_pages() {
    let xml = "<?xml version=\"1.0\" encoding=\"iso-8859-1\"?><DocumentData>\n\
<ProductVersion>2.0.7.0</ProductVersion>\n\
<Page Name=\"Page 1\">\n\
<PageSizeData>\n<Height>20.000000</Height>\n<Width>30.000000</Width>\n\
<Resolution>78.740000</Resolution>\n<ResolutionUnit>1</ResolutionUnit>\n\
<HeightWidthUnit>2</HeightWidthUnit>\n</PageSizeData>\n\
<Object Type=\"3\" Name=\"Photo1\" Locked=\"0\" Pinned=\"0\" GlobalShadowEnabled=\"1\">\n\
<Image Type=\"0\" File=\"AutoPlay\\Images\\p.jpg\" Alpha=\"255\" ApplyShape=\"0\" InvertShape=\"0\" ShapeFile=\"\" ApplyEraser=\"1\" InvertEraser=\"0\" EraserFile=\"AutoPlay\\Images\\e.png\">\n\
<ImageTransforms FlipX=\"1\" FlipY=\"0\" BGColor=\"00000000\" SourceWidth=\"300\" SourceHeight=\"200\">\n\
<Preadjust Zoom=\"1\" OffsetX=\"0\" OffsetY=\"0\" PatternScaleX=\"1\" PatternScaleY=\"1\">\n\
<Matrix sx=\"-1\" shy=\"0\" shx=\"0\" sy=\"1\" tx=\"300\" ty=\"0\"/>\n</Preadjust>\n\
<CropTransform ScaleX=\"1\" ScaleY=\"1\">\n<Matrix sx=\"1\" shy=\"0\" shx=\"0\" sy=\"1\" tx=\"0\" ty=\"0\"/>\n</CropTransform>\n\
</ImageTransforms>\n\
<EraserTransforms FlipX=\"0\" FlipY=\"0\" BGColor=\"0000\" SourceWidth=\"0\" SourceHeight=\"0\">\n\
<Preadjust Zoom=\"1\" OffsetX=\"0\" OffsetY=\"0\" PatternScaleX=\"1\" PatternScaleY=\"1\">\n\
<Matrix sx=\"1\" shy=\"0\" shx=\"0\" sy=\"1\" tx=\"0\" ty=\"0\"/>\n</Preadjust>\n\
<CropTransform ScaleX=\"1\" ScaleY=\"1\">\n<Matrix sx=\"1\" shy=\"0\" shx=\"0\" sy=\"1\" tx=\"0\" ty=\"0\"/>\n</CropTransform>\n\
</EraserTransforms>\n\
</Image>\n</Object>\n</Page>\n</DocumentData>\n";
    let doc = sbm::read(&latin1_crlf(xml)).unwrap();
    let page = &doc.pages[0];
    assert_eq!(page.size.dpi().map(|d| d.round()), Some(200.0));
    // No Width/Height attributes on the page: worked out from 30 x 20 cm.
    assert_eq!(page.width_px.round(), 2362.0);
    assert_eq!(page.height_px.round(), 1575.0);
    let img = page.objects[0].image.as_ref().unwrap();
    let t = img.transforms.as_ref().expect("<ImageTransforms> is read");
    assert!(t.flip_x);
    assert_eq!((t.source_width, t.source_height), (300.0, 200.0));
    assert_eq!(t.preadjust.matrix.sx, -1.0);
    assert!(img.apply_eraser && !img.invert_eraser);
    assert_eq!(img.eraser_file, "AutoPlay\\Images\\e.png");
    assert_eq!(img.eraser_transforms.as_ref().map(|e| e.source_width), Some(0.0));
}

/// Projects saved by the original app (R2, R12, T7 saved them under Wine into
/// the git-ignored `context/dumps`; see `research/project-format.md`). Each is
/// read whole, and what the original was told to put in it is checked.
/// Skipped where absent, so the gate does not need the original.
#[test]
fn reads_projects_saved_by_the_original_when_present() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps");
    // (file, objects per page, pictures with ImageTransforms)
    let samples: [(&str, &[usize], usize); 9] = [
        ("r2/s-blank/s-blank.sbm", &[0], 0),
        ("r2/s-paper/s-paper.sbm", &[1], 1),
        ("r2/s-photo/s-photo.sbm", &[2], 2),
        ("r2/s-text/s-text.sbm", &[3], 2),
        ("r2/s-embel/s-embel.sbm", &[4], 3),
        ("r12/r12-pages.sbm", &[0, 2], 0),
        ("r12/r12-pic.sbm", &[2], 1),
        ("r12/r12-text.sbm", &[3], 0),
        ("t7/T7shape/T7shape.sbm", &[1], 1),
    ];
    for (rel, objects, pictures) in samples {
        let path = root.join(rel);
        if !path.exists() {
            eprintln!("skipped: {} not here", path.display());
            continue;
        }
        let doc = sbm::read_file(&path).unwrap_or_else(|e| panic!("{rel}: {e}"));
        assert_eq!(doc.product_version, "2.0.7.0", "{rel}");
        let counts: Vec<usize> = doc.pages.iter().map(|p| p.objects.len()).collect();
        assert_eq!(counts, objects, "{rel}");
        let mut with_transforms = 0;
        for page in &doc.pages {
            // The page's pixel size agrees with its size in its own units.
            let w = page.size.to_pixels(page.size.width).expect("known unit");
            let h = page.size.to_pixels(page.size.height).expect("known unit");
            assert!(
                (w - page.width_px).abs() < 1.0,
                "{rel} {}: {w} vs {}",
                page.name,
                page.width_px
            );
            assert!(
                (h - page.height_px).abs() < 1.0,
                "{rel} {}: {h} vs {}",
                page.name,
                page.height_px
            );
            for obj in &page.objects {
                if let Some(img) = &obj.image {
                    let t = img.transforms.as_ref().unwrap_or_else(|| panic!("{rel} {}", obj.name));
                    assert!(t.source_width > 0.0, "{rel} {}", obj.name);
                    assert!(img.eraser_transforms.is_some(), "{rel} {}", obj.name);
                    with_transforms += 1;
                }
                if matches!(obj.kind, ObjectType::Picture | ObjectType::JournalText) {
                    let rect = obj.rectangle.as_ref().expect("a framed object has a rectangle");
                    assert!(rect.corners().is_some(), "{rel} {}", obj.name);
                }
            }
        }
        assert_eq!(with_transforms, pictures, "{rel}");
    }
    let shape = root.join("t7/T7shape/T7shape.sbm");
    if shape.exists() {
        let doc = sbm::read_file(&shape).unwrap();
        let img = doc.pages[0].objects[0].image.as_ref().unwrap();
        assert!(img.apply_shape && img.invert_shape);
        assert_eq!(img.shape_file, "AutoPlay\\Images\\photoshape-apple.png");
    }
    let pages = root.join("r12/r12-pages.sbm");
    if pages.exists() {
        let doc = sbm::read_file(&pages).unwrap();
        let (p1, p2) = (&doc.pages[0], &doc.pages[1]);
        assert_eq!((p1.size.height_width_unit, p1.size.resolution_unit), (2, 1));
        assert!(p1.background.tile_image);
        assert_eq!(p2.name, "A&B p");
        assert_eq!(p2.size.height_width_unit, 0);
        assert_eq!(p2.background.image_alpha, 127);
    }
    let text = root.join("r12/r12-text.sbm");
    if text.exists() {
        let doc = sbm::read_file(&text).unwrap();
        let texts: Vec<_> = doc.pages[0].objects.iter().filter_map(|o| o.text.clone()).collect();
        assert_eq!(texts, ["Journal one & two", "Ribbon <r>"]);
    }
}
