use crate::{Error, Id, Measure, Rect, Sizing, Style};
use std::collections::HashMap;

#[derive(Debug)]
struct Element {
    id: Id,
    parent: Option<usize>,
    style: Style,
    measure: Measure,
    children: Vec<usize>,
    rect: Rect,
    minimum: [f32; 2],
    content: [f32; 2],
}

/// Owned layout context. No global state, host objects, C calls or raw pointers.
/// Parents must be added before children; this also prevents cycles.
#[derive(Debug, Default)]
pub struct Layout {
    elements: Vec<Element>,
    ids: HashMap<Id, usize>,
}
impl Layout {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        self.elements.clear();
        self.ids.clear();
    }

    /// Add a node. Invalid declarations leave the tree unchanged.
    pub fn add(
        &mut self,
        id: Id,
        parent: Option<Id>,
        style: Style,
        measure: Measure,
    ) -> Result<(), Error> {
        if self.ids.contains_key(&id) {
            return Err(Error::DuplicateId(id));
        }
        if !style.valid()
            || !(0..2).all(|a| {
                measure.preferred[a].is_finite()
                    && measure.minimum[a].is_finite()
                    && measure.minimum[a] >= 0.
                    && measure.preferred[a] >= measure.minimum[a]
            })
        {
            return Err(Error::InvalidGeometry);
        }
        let parent_index = match parent {
            Some(p) => Some(*self.ids.get(&p).ok_or(Error::MissingParent(p))?),
            None if !self.elements.is_empty() => return Err(Error::MultipleRoots),
            None => None,
        };
        if let Some(target) = style.floating.and_then(|f| f.target)
            && !self.ids.contains_key(&target)
        {
            return Err(Error::MissingParent(target));
        }
        let index = self.elements.len();
        self.elements.push(Element {
            id,
            parent: parent_index,
            style,
            measure,
            children: Vec::new(),
            rect: Rect::default(),
            minimum: [0.; 2],
            content: [0.; 2],
        });
        self.ids.insert(id, index);
        if let Some(parent) = parent_index {
            self.elements[parent].children.push(index);
        }
        Ok(())
    }

    /// Resolve widths, then let the host remeasure wrapping content at that width,
    /// then resolve heights. This is Clay's width-before-text-before-height order.
    pub fn compute_with(
        &mut self,
        viewport: Rect,
        mut wrap: impl FnMut(Id, f32) -> Option<Measure>,
    ) -> Result<(), Error> {
        if self.elements.is_empty() {
            return Err(Error::MissingRoot);
        }
        if !viewport.position.iter().all(|v| v.is_finite())
            || !viewport.size.iter().all(|v| v.is_finite() && *v >= 0.)
        {
            return Err(Error::InvalidGeometry);
        }
        for axis in 0..2 {
            if axis == 1 {
                for node in &mut self.elements {
                    if let Some(measure) = wrap(node.id, node.rect.size[0]) {
                        if !measure
                            .preferred
                            .iter()
                            .chain(&measure.minimum)
                            .all(|v| v.is_finite() && *v >= 0.)
                            || (0..2).any(|a| measure.minimum[a] > measure.preferred[a])
                        {
                            return Err(Error::InvalidGeometry);
                        }
                        // Wrapping changes height, not the unwrapped intrinsic
                        // width used by the next resize pass.
                        node.measure.preferred[1] = measure.preferred[1];
                        node.measure.minimum[1] = measure.minimum[1];
                    }
                }
            }
            self.measure_axis(axis);
            let sizing = self.elements[0].style.sizing[axis];
            self.elements[0].rect.size[axis] = match sizing {
                Sizing::Fixed(value) => value,
                Sizing::Percent(p) => viewport.size[axis] * p,
                Sizing::Grow { min, max } => viewport.size[axis].clamp(min, max),
                Sizing::Fit { .. } => self.elements[0].rect.size[axis],
            };
            for parent in 0..self.elements.len() {
                if let Some(floating) = self.elements[parent].style.floating {
                    let target = floating
                        .target
                        .and_then(|id| self.ids.get(&id).copied())
                        .or(self.elements[parent].parent)
                        .unwrap_or(0);
                    let available = self.elements[target].rect.size[axis];
                    self.elements[parent].rect.size[axis] =
                        match self.elements[parent].style.sizing[axis] {
                            Sizing::Grow { min, max } => available.clamp(min, max),
                            Sizing::Percent(p) => available * p,
                            _ => self.elements[parent].rect.size[axis],
                        };
                }
                if axis == 1
                    && let Some(ratio) = self.elements[parent].style.aspect_ratio
                    && !matches!(self.elements[parent].style.sizing[1], Sizing::Fixed(_))
                {
                    let (min, max) = self.elements[parent].style.sizing[1].bounds();
                    self.elements[parent].rect.size[1] =
                        (self.elements[parent].rect.size[0] / ratio).clamp(min, max);
                }
                self.distribute(parent, axis);
            }
        }
        self.elements[0].rect.position = viewport.position;
        for parent in 0..self.elements.len() {
            self.position_floating(parent);
            self.position_children(parent);
        }
        Ok(())
    }
    pub fn compute(&mut self, viewport: Rect) -> Result<(), Error> {
        self.compute_with(viewport, |_, _| None)
    }
    pub fn rect(&self, id: Id) -> Option<Rect> {
        self.ids.get(&id).map(|i| self.elements[*i].rect)
    }
    pub fn content_size(&self, id: Id) -> Option<[f32; 2]> {
        self.ids.get(&id).map(|i| self.elements[*i].content)
    }
    pub fn rectangles(&self) -> impl Iterator<Item = (Id, Rect)> + '_ {
        self.elements.iter().map(|node| (node.id, node.rect))
    }

    /// Host-neutral draw/clip stream in tree order; the host associates visuals with IDs.
    pub fn commands(&self) -> Vec<crate::RenderCommand> {
        let mut output = Vec::new();
        if !self.elements.is_empty() {
            self.emit(0, &mut output);
        }
        output
    }
    fn emit(&self, index: usize, out: &mut Vec<crate::RenderCommand>) {
        let node = &self.elements[index];
        out.push(crate::RenderCommand::Element {
            id: node.id,
            rect: node.rect,
        });
        if node.style.clip.iter().any(|v| *v) {
            out.push(crate::RenderCommand::PushClip {
                rect: node.rect,
                axes: node.style.clip,
            });
        }
        for &child in &node.children {
            self.emit(child, out);
        }
        if node.style.clip.iter().any(|v| *v) {
            out.push(crate::RenderCommand::PopClip);
        }
    }
    /// Inspect geometry, overflow and source styles without a GUI dependency.
    pub fn inspect(&self) -> impl Iterator<Item = crate::DebugNode> + '_ {
        self.elements.iter().map(|node| crate::DebugNode {
            id: node.id,
            parent: node.parent.map(|i| self.elements[i].id),
            rect: node.rect,
            content: node.content,
            style: node.style,
        })
    }
    pub fn hit_test(&self, point: [f32; 2]) -> Vec<Id> {
        self.elements
            .iter()
            .filter(|node| {
                if !node.rect.contains(point) {
                    return false;
                }
                let mut parent = node.parent;
                while let Some(index) = parent {
                    let ancestor = &self.elements[index];
                    if (0..2).any(|a| {
                        ancestor.style.clip[a]
                            && (point[a] < ancestor.rect.position[a]
                                || point[a] >= ancestor.rect.position[a] + ancestor.rect.size[a])
                    }) {
                        return false;
                    }
                    parent = ancestor.parent;
                }
                true
            })
            .map(|node| node.id)
            .collect()
    }

    fn measure_axis(&mut self, axis: usize) {
        for i in (0..self.elements.len()).rev() {
            let node = &self.elements[i];
            let style = node.style;
            let along = style.direction.axis() == axis;
            let padding = style.padding.sum(axis);
            let gaps = if along {
                style.gap
                    * node
                        .children
                        .iter()
                        .filter(|&&i| self.elements[i].style.floating.is_none())
                        .count()
                        .saturating_sub(1) as f32
            } else {
                0.
            };
            let mut preferred = node.measure.preferred[axis];
            let mut minimum = node.measure.minimum[axis];
            for &child in &node.children {
                let child = &self.elements[child];
                if child.style.floating.is_some() {
                    continue;
                }
                preferred = if along {
                    preferred + child.rect.size[axis]
                } else {
                    preferred.max(child.rect.size[axis])
                };
                if !style.clip[axis] {
                    minimum = if along {
                        minimum + child.minimum[axis]
                    } else {
                        minimum.max(child.minimum[axis])
                    };
                }
            }
            let (min, max) = style.sizing[axis].bounds();
            let node = &mut self.elements[i];
            node.rect.size[axis] = if matches!(style.sizing[axis], Sizing::Percent(_)) {
                0.
            } else {
                (preferred + padding + gaps).clamp(min, max)
            };
            node.minimum[axis] = (minimum + padding + gaps).clamp(min, max);
            if axis == 1
                && let Some(ratio) = style.aspect_ratio
                && !matches!(style.sizing[1], Sizing::Fixed(_))
            {
                let height = (node.rect.size[0] / ratio).clamp(min, max);
                node.rect.size[1] = height;
                node.minimum[1] = height;
            }
        }
    }

    fn distribute(&mut self, parent: usize, axis: usize) {
        let style = self.elements[parent].style;
        let along = style.direction.axis() == axis;
        let available = (self.elements[parent].rect.size[axis] - style.padding.sum(axis)).max(0.);
        let children: Vec<_> = self.elements[parent]
            .children
            .iter()
            .copied()
            .filter(|&i| self.elements[i].style.floating.is_none())
            .collect();
        let count = children.len();
        let gaps = if along {
            style.gap * count.saturating_sub(1) as f32
        } else {
            0.
        };
        let mut total = gaps;
        let mut resizable = Vec::with_capacity(count);
        for index in children {
            let child = &mut self.elements[index];
            if let Sizing::Percent(p) = child.style.sizing[axis] {
                child.rect.size[axis] = (available - gaps).max(0.) * p;
            }
            total = if along {
                total + child.rect.size[axis]
            } else {
                total.max(child.rect.size[axis])
            };
            if child.style.sizing[axis].resizable()
                && !(axis == 1 && child.style.aspect_ratio.is_some())
            {
                resizable.push(index);
            }
        }
        if !along {
            let limit = if style.clip[axis] {
                available.max(total)
            } else {
                available
            };
            for index in resizable {
                let child = &mut self.elements[index];
                if let Sizing::Grow { max, .. } = child.style.sizing[axis] {
                    child.rect.size[axis] = limit.min(max);
                }
                child.rect.size[axis] = child.rect.size[axis].min(limit).max(child.minimum[axis]);
            }
            return;
        }
        let free = available - total;
        if free < 0. && style.clip[axis] {
            return;
        }
        if free > 0. {
            resizable
                .retain(|&i| matches!(self.elements[i].style.sizing[axis], Sizing::Grow { .. }));
        }
        self.balance(axis, free, resizable);
    }

    // Clay grows the smallest children first, and shrinks the largest first.
    // Iteratively respect each min/max; a capped sibling cannot absorb space.
    fn balance(&mut self, axis: usize, mut remaining: f32, mut candidates: Vec<usize>) {
        let grow = remaining > 0.;
        while remaining.abs() > 0.01 && !candidates.is_empty() {
            let extreme = candidates
                .iter()
                .map(|&i| self.elements[i].rect.size[axis])
                .reduce(|a, b| if grow { a.min(b) } else { a.max(b) })
                .unwrap_or(0.);
            let mut step = remaining.abs() / candidates.len() as f32;
            for &i in &candidates {
                let distance = (self.elements[i].rect.size[axis] - extreme).abs();
                if distance > 0.01 {
                    step = step.min(distance);
                }
            }
            let before = remaining;
            for &i in &candidates {
                let child = &mut self.elements[i];
                let old = child.rect.size[axis];
                if (old - extreme).abs() > 0.01 {
                    continue;
                }
                let max = child.style.sizing[axis].bounds().1;
                child.rect.size[axis] =
                    (old + if grow { step } else { -step }).clamp(child.minimum[axis], max);
                remaining -= child.rect.size[axis] - old;
            }
            candidates.retain(|&i| {
                let child = &self.elements[i];
                if grow {
                    child.rect.size[axis] < child.style.sizing[axis].bounds().1 - 0.01
                } else {
                    child.rect.size[axis] > child.minimum[axis] + 0.01
                }
            });
            if (remaining - before).abs() < f32::EPSILON {
                break;
            }
        }
    }

    fn position_floating(&mut self, index: usize) {
        let Some(floating) = self.elements[index].style.floating else {
            return;
        };
        let target = floating
            .target
            .and_then(|id| self.ids.get(&id).copied())
            .or(self.elements[index].parent)
            .unwrap_or(0);
        let target = self.elements[target].rect;
        let child = &mut self.elements[index];
        for axis in 0..2 {
            child.rect.position[axis] = target.position[axis]
                + target.size[axis] * floating.anchor[axis]
                - child.rect.size[axis] * floating.pivot[axis]
                + floating.offset[axis];
        }
    }
    fn position_children(&mut self, parent: usize) {
        let node = &self.elements[parent];
        let style = node.style;
        let along = style.direction.axis();
        let cross = 1 - along;
        let mut content = [0_f32; 2];
        for &child in &node.children {
            if self.elements[child].style.floating.is_some() {
                continue;
            }
            content[along] += self.elements[child].rect.size[along];
            content[cross] = content[cross].max(self.elements[child].rect.size[cross]);
        }
        content[along] += style.gap
            * node
                .children
                .iter()
                .filter(|&&i| self.elements[i].style.floating.is_none())
                .count()
                .saturating_sub(1) as f32;
        let available = [
            node.rect.size[0] - style.padding.sum(0),
            node.rect.size[1] - style.padding.sum(1),
        ];
        let position = node.rect.position;
        let mut cursor = style.alignment[along].offset(available[along] - content[along]);
        for offset in 0..node.children.len() {
            let index = self.elements[parent].children[offset];
            if self.elements[index].style.floating.is_some() {
                continue;
            }
            let child = &mut self.elements[index];
            child.rect.position[along] =
                position[along] + style.padding.start(along) + cursor + style.child_offset[along];
            child.rect.position[cross] = position[cross]
                + style.padding.start(cross)
                + style.alignment[cross].offset(available[cross] - child.rect.size[cross])
                + style.child_offset[cross];
            cursor += child.rect.size[along] + style.gap;
        }
        self.elements[parent].content = [
            content[0] + style.padding.sum(0),
            content[1] + style.padding.sum(1),
        ];
    }
}
