use openscrap::model::*;

fn page_with_three() -> (Page, ItemId, ItemId, ItemId) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let photo = page
        .add(ItemKind::Photo { source: "beach.jpg".into() }, Placement::new(1.0, 1.0, 4.0, 3.0));
    let mat = page.add(
        ItemKind::Paper { paper: Paper::Solid(Rgba { r: 200, g: 30, b: 30, a: 255 }) },
        Placement::new(0.5, 0.5, 5.0, 4.0),
    );
    let title = page.add(
        ItemKind::Text(TextItem::new("Summer", "Georgia", 36.0)),
        Placement::new(2.0, 8.0, 6.0, 1.0),
    );
    (page, photo, mat, title)
}

#[test]
fn new_page_is_empty_on_white() {
    let page = Page::new(Size::new(12.0, 12.0));
    assert!(page.is_empty());
    assert_eq!(page.background, Paper::Solid(Rgba::WHITE));
    assert_eq!(page.size, Size::new(12.0, 12.0));
}

#[test]
fn add_puts_items_on_top_with_unique_ids() {
    let (page, photo, mat, title) = page_with_three();
    assert_eq!(page.ids(), vec![photo, mat, title]);
    assert_eq!(page.z_index(title), Some(2));
    assert_ne!(photo, mat);
}

#[test]
fn background_can_be_an_image_paper() {
    let mut page = Page::new(Size::new(8.5, 11.0));
    page.background = Paper::Image("papers/blue-gingham.jpg".into());
    assert_eq!(page.background, Paper::Image("papers/blue-gingham.jpg".into()));
}

#[test]
fn remove_takes_the_item_and_ids_are_not_reused() {
    let (mut page, photo, mat, title) = page_with_three();
    let removed = page.remove(mat).unwrap();
    assert_eq!(removed.id, mat);
    assert_eq!(page.ids(), vec![photo, title]);
    assert_eq!(page.remove(mat), Err(ModelError::NoSuchItem(mat)));
    let sticker = page.add(
        ItemKind::Embellishment { source: "star.png".into() },
        Placement::new(0.0, 0.0, 1.0, 1.0),
    );
    assert!(![photo, mat, title].contains(&sticker));
}

#[test]
fn reorder_forward_and_backward_one_layer() {
    let (mut page, photo, mat, title) = page_with_three();
    // Put the mat under the photo.
    page.send_backward(mat).unwrap();
    assert_eq!(page.ids(), vec![mat, photo, title]);
    page.bring_forward(photo).unwrap();
    assert_eq!(page.ids(), vec![mat, title, photo]);
    // At the ends: no change.
    page.bring_forward(photo).unwrap();
    assert_eq!(page.ids(), vec![mat, title, photo]);
    page.send_backward(mat).unwrap();
    assert_eq!(page.ids(), vec![mat, title, photo]);
}

#[test]
fn reorder_to_front_back_and_exact_layer() {
    let (mut page, photo, mat, title) = page_with_three();
    page.bring_to_front(photo).unwrap();
    assert_eq!(page.ids(), vec![mat, title, photo]);
    page.send_to_back(title).unwrap();
    assert_eq!(page.ids(), vec![title, mat, photo]);
    page.set_z_index(photo, 1).unwrap();
    assert_eq!(page.ids(), vec![title, photo, mat]);
    page.set_z_index(title, 99).unwrap();
    assert_eq!(page.ids(), vec![photo, mat, title]);
}

#[test]
fn reorder_unknown_item_is_an_error_and_changes_nothing() {
    let (mut page, photo, mat, title) = page_with_three();
    let ghost = ItemId(999);
    assert_eq!(page.bring_forward(ghost), Err(ModelError::NoSuchItem(ghost)));
    assert_eq!(page.send_backward(ghost), Err(ModelError::NoSuchItem(ghost)));
    assert_eq!(page.bring_to_front(ghost), Err(ModelError::NoSuchItem(ghost)));
    assert_eq!(page.send_to_back(ghost), Err(ModelError::NoSuchItem(ghost)));
    assert_eq!(page.set_z_index(ghost, 0), Err(ModelError::NoSuchItem(ghost)));
    assert_eq!(page.ids(), vec![photo, mat, title]);
}

#[test]
fn move_to_and_move_by() {
    let (mut page, photo, mat, _) = page_with_three();
    page.move_to(photo, 3.0, 4.5).unwrap();
    let p = page.get(photo).unwrap().placement;
    assert_eq!((p.x, p.y), (3.0, 4.5));
    page.move_by(photo, -1.0, 0.5).unwrap();
    let p = page.get(photo).unwrap().placement;
    assert_eq!((p.x, p.y), (2.0, 5.0));
    // Size, rotation and other items untouched; layer order too.
    assert_eq!(p.size, Size::new(4.0, 3.0));
    assert_eq!(p.rotation, 0.0);
    assert_eq!(page.get(mat).unwrap().placement, Placement::new(0.5, 0.5, 5.0, 4.0));
    assert_eq!(page.z_index(photo), Some(0));
}

#[test]
fn move_can_go_off_the_page() {
    let (mut page, photo, _, _) = page_with_three();
    page.move_to(photo, -2.0, 13.0).unwrap();
    let p = page.get(photo).unwrap().placement;
    assert_eq!((p.x, p.y), (-2.0, 13.0));
}

#[test]
fn move_unknown_item_is_an_error() {
    let (mut page, ..) = page_with_three();
    let ghost = ItemId(42);
    assert_eq!(page.move_to(ghost, 0.0, 0.0), Err(ModelError::NoSuchItem(ghost)));
    assert_eq!(page.move_by(ghost, 1.0, 1.0), Err(ModelError::NoSuchItem(ghost)));
}

#[test]
fn resize_and_rotate() {
    let (mut page, photo, _, title) = page_with_three();
    page.resize(photo, Size::new(6.0, 4.5)).unwrap();
    assert_eq!(page.get(photo).unwrap().placement.size, Size::new(6.0, 4.5));
    page.rotate_to(title, -15.0).unwrap();
    assert_eq!(page.get(title).unwrap().placement.rotation, 345.0);
    page.rotate_by(title, 30.0).unwrap();
    assert_eq!(page.get(title).unwrap().placement.rotation, 15.0);
    page.rotate_by(title, 720.0).unwrap();
    assert_eq!(page.get(title).unwrap().placement.rotation, 15.0);
}

#[test]
fn kind_mut_edits_text_without_touching_layers() {
    let (mut page, photo, mat, title) = page_with_three();
    if let Some(ItemKind::Text(t)) = page.kind_mut(title) {
        t.text = "Summer 2026".into();
    }
    match &page.get(title).unwrap().kind {
        ItemKind::Text(t) => assert_eq!(t.text, "Summer 2026"),
        other => panic!("not text: {other:?}"),
    }
    assert_eq!(page.ids(), vec![photo, mat, title]);
    assert!(page.kind_mut(ItemId(999)).is_none());
}

#[test]
fn add_normalises_rotation() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(
        ItemKind::Embellishment { source: "bow.png".into() },
        Placement::new(0.0, 0.0, 1.0, 1.0).rotated(370.0),
    );
    assert_eq!(page.get(id).unwrap().placement.rotation, 10.0);
}

// Corner points copied from the original's Crafty Charm template (page 1),
// saved at 200 pixels per inch. See research/page-geometry.md.
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn from_corners_unrotated_photo_well() {
    let p = Placement::from_corners(
        [
            (1268.827930174564, 91.77057356608478),
            (2307.231920199502, 91.77057356608478),
            (2307.231920199502, 1130.174563591022),
            (1268.827930174564, 1130.174563591022),
        ],
        200.0,
    );
    assert!(close(p.x, 6.344), "{p:?}");
    assert!(close(p.y, 0.459), "{p:?}");
    assert!(close(p.size.width, 5.192), "{p:?}");
    assert!(close(p.size.height, 5.192), "{p:?}");
    assert_eq!(p.rotation, 0.0);
}

#[test]
fn from_corners_quarter_turn_is_clockwise() {
    // The safety pin on the right edge: its clasp points down in the
    // template's thumbnail, so the 200 x 82 image is turned 90° clockwise.
    let p = Placement::from_corners(
        [
            (2384.928932188135, 1704.664618940454),
            (2384.928932188135, 2147.958822456058),
            (2203.178308746737, 2147.958822456056),
            (2203.178308746738, 1704.664618940455),
        ],
        200.0,
    );
    assert!(close(p.rotation, 90.0), "{p:?}");
    assert!(close(p.size.width, 443.294 / 200.0), "{p:?}");
    assert!(close(p.size.height, 181.751 / 200.0), "{p:?}");
    // The unrotated box shares the turned box's centre.
    assert!(close(p.x + p.size.width / 2.0, 2294.054 / 200.0), "{p:?}");
    assert!(close(p.y + p.size.height / 2.0, 1926.312 / 200.0), "{p:?}");
}

#[test]
fn from_corners_tilted_pin_is_counter_clockwise() {
    // The pin by the journal oval points up and to the right: 59.5° the
    // other way, which is 300.5° clockwise.
    let p = Placement::from_corners(
        [
            (1206.016559079946, 1889.730244265008),
            (1430.73559427259, 1507.616248064112),
            (1587.402332714957, 1599.751052493097),
            (1362.683297522313, 1981.865048693993),
        ],
        200.0,
    );
    assert!((p.rotation - 300.46).abs() < 0.01, "{p:?}");
    assert!(close(p.size.width / p.size.height, 2.439), "{p:?}");
}
