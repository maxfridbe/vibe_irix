use clay_layout::*;
fn add(l: &mut Layout, id: u64, parent: Option<u64>, style: Style) {
    l.add(Id(id), parent.map(Id), style, Measure::default())
        .unwrap();
}
#[test]
fn floating_overlay_attaches_after_nested_target_without_affecting_flow() {
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::Fixed(300.); 2],
            ..Default::default()
        },
    );
    add(
        &mut l,
        1,
        Some(0),
        Style {
            sizing: [Sizing::Fixed(100.); 2],
            padding: Padding::all(10.),
            ..Default::default()
        },
    );
    add(
        &mut l,
        2,
        Some(1),
        Style {
            sizing: [Sizing::Fixed(40.); 2],
            ..Default::default()
        },
    );
    add(
        &mut l,
        3,
        Some(0),
        Style {
            sizing: [Sizing::Fixed(20.); 2],
            floating: Some(Floating {
                target: Some(Id(2)),
                anchor: [1.; 2],
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    l.compute(Rect {
        position: [5.; 2],
        size: [300.; 2],
    })
    .unwrap();
    assert_eq!(l.rect(Id(3)).unwrap().position, [55.; 2]);
    assert_eq!(l.content_size(Id(0)).unwrap(), [100.; 2]);
    assert_eq!(l.inspect().count(), 4);
}
#[test]
fn aspect_ratio_follows_resolved_width_on_resize() {
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::GROW; 2],
            direction: Direction::Column,
            ..Default::default()
        },
    );
    add(
        &mut l,
        1,
        Some(0),
        Style {
            sizing: [Sizing::GROW, Sizing::FIT],
            aspect_ratio: Some(2.),
            ..Default::default()
        },
    );
    for width in [200., 400.] {
        l.compute(Rect {
            position: [0.; 2],
            size: [width, 500.],
        })
        .unwrap();
        assert_eq!(l.rect(Id(1)).unwrap().size, [width, width / 2.]);
    }
}
#[test]
fn clip_commands_and_picking_use_same_ancestor_bounds() {
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::Fixed(50.); 2],
            clip: [true; 2],
            ..Default::default()
        },
    );
    add(
        &mut l,
        1,
        Some(0),
        Style {
            sizing: [Sizing::Fixed(200.); 2],
            ..Default::default()
        },
    );
    l.compute(Rect::default()).unwrap();
    assert!(l.hit_test([70., 10.]).is_empty());
    assert_eq!(l.hit_test([10., 10.]), vec![Id(0), Id(1)]);
    assert!(matches!(l.commands()[1], RenderCommand::PushClip { .. }));
    assert_eq!(l.commands().last(), Some(&RenderCommand::PopClip));
}
#[test]
fn token_cache_reflows_unicode_and_separates_fonts() {
    let mut cache = TextCache::new(20);
    let mut calls = 0;
    let mut measure = |s: &str| {
        calls += 1;
        s.chars().count() as f32 * 10.
    };
    let first = cache
        .wrap("one two\n三", 1, 40., 12., &mut measure)
        .unwrap();
    assert_eq!(first.lines, vec!["one", "two", "三"]);
    let before = calls;
    let wider = cache
        .wrap("one two\n三", 1, 100., 12., |_| panic!("cached"))
        .unwrap();
    assert_eq!(wider.lines, vec!["one two", "三"]);
    cache
        .wrap("one", 2, 100., 12., |s| {
            calls += 1;
            s.len() as f32
        })
        .unwrap();
    assert!(calls > before);
}
#[test]
fn momentum_decays_stops_at_edges_and_reclamps_after_resize() {
    let mut s = ScrollState::default();
    s.begin_drag();
    s.drag([0., -50.], 0.05, [0., 1000.]);
    s.end_drag();
    assert!(s.tick(0.1, [0., 1000.]));
    assert!(s.offset[1] > 50.);
    for _ in 0..200 {
        s.tick(0.016, [0., 1000.]);
    }
    assert!(!s.tick(0.1, [0., 1000.]));
    s.tick(0.1, [0., 10.]);
    assert_eq!(s.offset[1], 10.);
    s.wheel([0., 500.], [0., 100.]);
    assert_eq!(s.offset[1], 0.);
}
