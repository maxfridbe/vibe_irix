use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub position: [f32; 2],
    pub size: [f32; 2],
}
impl Rect {
    pub fn contains(self, point: [f32; 2]) -> bool {
        (0..2).all(|a| point[a] >= self.position[a] && point[a] < self.position[a] + self.size[a])
    }
}

/// Stable caller-owned identifier; independent of allocation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Id(pub u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sizing {
    Fixed(f32),
    /// Fraction of parent's inner size, excluding gaps on the layout axis.
    Percent(f32),
    Fit {
        min: f32,
        max: f32,
    },
    Grow {
        min: f32,
        max: f32,
    },
}
impl Sizing {
    pub const FIT: Self = Self::Fit {
        min: 0.,
        max: f32::MAX,
    };
    pub const GROW: Self = Self::Grow {
        min: 0.,
        max: f32::MAX,
    };
    pub(crate) fn bounds(self) -> (f32, f32) {
        match self {
            Self::Fixed(value) => (value, value),
            Self::Percent(_) => (0., f32::MAX),
            Self::Fit { min, max } | Self::Grow { min, max } => (min, max),
        }
    }
    pub(crate) fn resizable(self) -> bool {
        matches!(self, Self::Fit { .. } | Self::Grow { .. })
    }
    pub(crate) fn valid(self) -> bool {
        let (min, max) = self.bounds();
        min.is_finite()
            && max.is_finite()
            && min >= 0.
            && max >= min
            && !matches!(self, Self::Percent(p) if !p.is_finite() || !(0. ..=1.).contains(&p))
    }
}
impl Default for Sizing {
    fn default() -> Self {
        Self::FIT
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Row,
    Column,
}
impl Direction {
    pub(crate) fn axis(self) -> usize {
        usize::from(self == Self::Column)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}
impl Align {
    pub(crate) fn offset(self, free: f32) -> f32 {
        free * match self {
            Self::Start => 0.,
            Self::Center => 0.5,
            Self::End => 1.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Padding {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
impl Padding {
    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }
    pub(crate) fn sum(self, axis: usize) -> f32 {
        if axis == 0 {
            self.left + self.right
        } else {
            self.top + self.bottom
        }
    }
    pub(crate) fn start(self, axis: usize) -> f32 {
        if axis == 0 { self.left } else { self.top }
    }
}

/// Attach outside normal flow to an earlier element (or the layout parent).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Floating {
    pub target: Option<Id>,
    /// Fractions of target and own bounds, from top-left (0) to bottom-right (1).
    pub anchor: [f32; 2],
    pub pivot: [f32; 2],
    pub offset: [f32; 2],
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    pub sizing: [Sizing; 2],
    pub direction: Direction,
    pub padding: Padding,
    pub gap: f32,
    pub alignment: [Align; 2],
    /// Clipped axes allow children to overflow instead of compressing.
    pub clip: [bool; 2],
    /// Negative logical offsets scroll the children inside a clipped viewport.
    pub child_offset: [f32; 2],
    /// Width / height. Resolves an unfixed height from the computed width.
    pub aspect_ratio: Option<f32>,
    pub floating: Option<Floating>,
}
impl Style {
    pub(crate) fn valid(self) -> bool {
        self.aspect_ratio.is_none_or(|r| r.is_finite() && r > 0.)
            && self.floating.is_none_or(|f| {
                f.anchor
                    .into_iter()
                    .chain(f.pivot)
                    .chain(f.offset)
                    .all(f32::is_finite)
            })
            && self.sizing.iter().all(|s| s.valid())
            && [
                self.gap,
                self.padding.left,
                self.padding.right,
                self.padding.top,
                self.padding.bottom,
            ]
            .iter()
            .all(|v| v.is_finite() && *v >= 0.)
            && self.child_offset.iter().all(|v| v.is_finite())
    }
}

/// Host-provided intrinsic size and minimum (e.g. measured text and longest word).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    pub preferred: [f32; 2],
    pub minimum: [f32; 2],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    DuplicateId(Id),
    MissingParent(Id),
    InvalidGeometry,
    MissingRoot,
    MultipleRoots,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "layout error: {self:?}")
    }
}
impl std::error::Error for Error {}

/// Renderer adapters supply the actual text, borders and images for each ID.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderCommand {
    Element { id: Id, rect: Rect },
    PushClip { rect: Rect, axes: [bool; 2] },
    PopClip,
}
#[derive(Clone, Copy, Debug)]
pub struct DebugNode {
    pub id: Id,
    pub parent: Option<Id>,
    pub rect: Rect,
    pub content: [f32; 2],
    pub style: Style,
}
