use clay_layout::*;
fn add(layout: &mut Layout, id: u64, parent: Option<u64>, style: Style) {
    layout
        .add(Id(id), parent.map(Id), style, Measure::default())
        .unwrap();
}
fn fixture(case: usize) -> Layout {
    let width = [64., 120., 320., 640.][case % 4];
    let height = [80., 240., 480.][case / 4 % 3];
    let direction = if case < 12 {
        Direction::Row
    } else {
        Direction::Column
    };
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::Fixed(width), Sizing::Fixed(height)],
            padding: Padding {
                left: 4.,
                right: 6.,
                top: 8.,
                bottom: 10.,
            },
            gap: 3.,
            direction,
            alignment: [Align::Center; 2],
            ..Style::default()
        },
    );
    add(
        &mut l,
        1,
        Some(0),
        Style {
            sizing: [Sizing::Fixed(20.), Sizing::Fixed(18.)],
            ..Style::default()
        },
    );
    add(
        &mut l,
        2,
        Some(0),
        Style {
            sizing: [
                Sizing::Grow { min: 12., max: 80. },
                Sizing::Grow { min: 8., max: 100. },
            ],
            ..Style::default()
        },
    );
    add(
        &mut l,
        3,
        Some(0),
        Style {
            sizing: [Sizing::Percent(0.25), Sizing::Percent(0.4)],
            ..Style::default()
        },
    );
    add(
        &mut l,
        4,
        Some(0),
        Style {
            sizing: [Sizing::Fit { min: 0., max: 200. }; 2],
            direction,
            padding: Padding::all(2.),
            gap: 2.,
            ..Style::default()
        },
    );
    add(
        &mut l,
        5,
        Some(4),
        Style {
            sizing: [Sizing::Fixed(14.), Sizing::Fixed(11.)],
            ..Style::default()
        },
    );
    add(
        &mut l,
        6,
        Some(4),
        Style {
            sizing: [Sizing::Fixed(10.), Sizing::Fixed(9.)],
            ..Style::default()
        },
    );
    l.compute(Rect {
        position: [0.; 2],
        size: [width, height],
    })
    .unwrap();
    l
}
#[test]
fn matches_upstream_c_geometry() {
    assert_eq!(include_str!("oracle.txt").lines().count(), 168);
    let layouts: Vec<_> = (0..24).map(fixture).collect();
    for line in include_str!("oracle.txt").lines() {
        let values: Vec<f32> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let case = values[0] as usize;
        let id = Id(values[1] as u64);
        let actual = layouts[case].rect(id).unwrap();
        for (actual, expected) in actual.position.iter().chain(&actual.size).zip(&values[2..]) {
            assert!(
                (actual - expected).abs() < 0.02,
                "case {case}, {id:?}: {actual} != {expected}"
            );
        }
    }
}
#[test]
fn invalid_inputs_leave_tree_usable() {
    let mut l = Layout::new();
    assert_eq!(
        l.add(Id(1), Some(Id(0)), Style::default(), Measure::default()),
        Err(Error::MissingParent(Id(0)))
    );
    add(&mut l, 0, None, Style::default());
    assert_eq!(
        l.add(Id(0), None, Style::default(), Measure::default()),
        Err(Error::DuplicateId(Id(0)))
    );
    assert_eq!(
        l.add(
            Id(1),
            Some(Id(0)),
            Style {
                sizing: [Sizing::Fixed(f32::NAN); 2],
                ..Style::default()
            },
            Measure::default()
        ),
        Err(Error::InvalidGeometry)
    );
    l.compute(Rect::default()).unwrap();
    assert_eq!(l.rectangles().count(), 1);
}
#[test]
fn clipped_content_preserves_size_and_scroll_offset() {
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::Fixed(100.); 2],
            direction: Direction::Column,
            clip: [false, true],
            child_offset: [0., -40.],
            ..Style::default()
        },
    );
    add(
        &mut l,
        1,
        Some(0),
        Style {
            sizing: [Sizing::GROW, Sizing::Fixed(300.)],
            ..Style::default()
        },
    );
    l.compute(Rect::default()).unwrap();
    assert_eq!(
        l.rect(Id(1)).unwrap(),
        Rect {
            position: [0., -40.],
            size: [100., 300.]
        }
    );
    assert_eq!(l.content_size(Id(0)), Some([100., 300.]));
}
#[test]
fn wrapping_reflows_parent_height_after_width_resolution() {
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::Fixed(80.), Sizing::FIT],
            direction: Direction::Column,
            ..Style::default()
        },
    );
    l.add(
        Id(1),
        Some(Id(0)),
        Style::default(),
        Measure {
            preferred: [160., 20.],
            minimum: [40., 20.],
        },
    )
    .unwrap();
    l.compute_with(Rect::default(), |id, width| {
        (id == Id(1)).then(|| {
            assert_eq!(width, 80.);
            Measure {
                preferred: [80., 40.],
                minimum: [40., 40.],
            }
        })
    })
    .unwrap();
    assert_eq!(l.rect(Id(0)).unwrap().size, [80., 40.]);
}
#[test]
fn independent_contexts_and_repeated_resize() {
    let first = fixture(0);
    let mut second = fixture(23);
    second.clear();
    add(
        &mut second,
        0,
        None,
        Style {
            sizing: [Sizing::GROW; 2],
            ..Style::default()
        },
    );
    for factor in [0.3, 1., 2.] {
        second
            .compute(Rect {
                position: [0.; 2],
                size: [320. * factor, 240. * factor],
            })
            .unwrap();
        assert_eq!(
            second.rect(Id(0)).unwrap().size,
            [320. * factor, 240. * factor]
        );
    }
    assert_eq!(first.rect(Id(0)).unwrap().size, [64., 80.]);
}

#[test]
fn wrapped_text_recovers_intrinsic_width_after_resize() {
    let mut l = Layout::new();
    add(
        &mut l,
        0,
        None,
        Style {
            sizing: [Sizing::GROW, Sizing::FIT],
            direction: Direction::Column,
            ..Style::default()
        },
    );
    l.add(
        Id(1),
        Some(Id(0)),
        Style::default(),
        Measure {
            preferred: [160., 20.],
            minimum: [40., 20.],
        },
    )
    .unwrap();
    for width in [80., 200., 80.] {
        l.compute_with(
            Rect {
                position: [0.; 2],
                size: [width, 300.],
            },
            |id, width| {
                (id == Id(1)).then_some(Measure {
                    preferred: [width, if width < 160. { 40. } else { 20. }],
                    minimum: [40., 20.],
                })
            },
        )
        .unwrap();
        assert_eq!(l.rect(Id(1)).unwrap().size[0], width.min(160.));
        assert_eq!(
            l.rect(Id(0)).unwrap().size[1],
            if width < 160. { 40. } else { 20. }
        );
    }
}
