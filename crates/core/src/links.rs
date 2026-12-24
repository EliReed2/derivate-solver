//! Builds the tree after a change and keeps the record of where each part
//! came from and went to (DE-4). A part that lasts keeps its id. A new part
//! names the part it comes out of; one that goes names the part it joins, or
//! the parts it cancels with.

use std::collections::{BTreeMap, BTreeSet};

use crate::expr::{Expr, Id, Node};
use crate::fraction::Fraction;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leave {
    Into(Id),
    Cancel(Vec<Id>),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Links {
    pub enter: BTreeMap<Id, Id>,
    pub leave: BTreeMap<Id, Leave>,
}

/// Whether a node puts a number, a letter or a name on the stage, rather than
/// a sign, a bracket or a bar.
pub fn shows_content(e: &Expr) -> bool {
    matches!(
        e.node,
        Node::Num(_) | Node::X | Node::E | Node::Exp(_) | Node::Call(..) | Node::Sqrt(_)
    )
}

#[derive(Debug, Clone, Default)]
pub struct Maker {
    next: Id,
    used: BTreeSet<Id>,
    pub links: Links,
}

impl Maker {
    /// New ids start above every id in `tree`.
    pub fn above(tree: &Expr) -> Maker {
        Maker {
            next: tree.ids().into_iter().max().unwrap_or(0),
            ..Maker::default()
        }
    }

    /// Forgets the links of the change before.
    pub fn begin(&mut self) {
        self.used.clear();
        self.links = Links::default();
    }

    pub fn make(&mut self, node: Node) -> Expr {
        self.next += 1;
        Expr { id: self.next, node }
    }

    pub fn from(&mut self, node: Node, source: Id) -> Expr {
        let e = self.make(node);
        self.links.enter.insert(e.id, source);
        e
    }

    /// A second copy of `e`, each part of it coming out of the first.
    pub fn copy(&mut self, e: &Expr) -> Expr {
        let mut out = e.clone();
        self.renumber(&mut out);
        out
    }

    fn renumber(&mut self, e: &mut Expr) {
        self.next += 1;
        self.links.enter.insert(self.next, e.id);
        e.id = self.next;
        for c in e.children_mut() {
            self.renumber(c);
        }
    }

    /// `e` itself the first time it is asked for, and a copy after that.
    pub fn reuse(&mut self, e: &Expr) -> Expr {
        if self.used.insert(e.id) {
            e.clone()
        } else {
            self.copy(e)
        }
    }

    /// A number made from `sources`. One that already shows it is kept.
    pub fn num(&mut self, value: Fraction, sources: &[&Expr]) -> Expr {
        let node = Node::Num(value);
        let kept = sources
            .iter()
            .find(|s| s.node == node && !self.used.contains(&s.id))
            .map(|s| s.id);
        let out = match (kept, sources.first()) {
            (Some(id), _) => {
                self.used.insert(id);
                Expr { id, node }
            }
            (None, Some(s)) => self.from(node, s.id),
            (None, None) => self.make(node),
        };
        for s in sources {
            self.gone(s, out.id);
        }
        out
    }

    /// A number with its minus sign, if it has one, as a node of its own.
    pub fn signed(&mut self, value: Fraction, sources: &[&Expr]) -> Expr {
        let n = self.num(value.abs(), sources);
        if value.is_negative() {
            self.make(Node::Neg(n.into()))
        } else {
            n
        }
    }

    /// `e` and all its parts go into the node `into`.
    pub fn gone(&mut self, e: &Expr, into: Id) {
        for id in e.ids() {
            // what cancels does not also join
            let cancels = matches!(self.links.leave.get(&id), Some(Leave::Cancel(_)));
            if id != into && !cancels && !self.used.contains(&id) {
                self.links.leave.insert(id, Leave::Into(into));
            }
        }
    }

    /// Each part of `e` goes into the matching part of `twin`.
    pub fn joins(&mut self, e: &Expr, twin: &Expr) {
        for (a, b) in e.ids().into_iter().zip(twin.ids()) {
            if a != b {
                self.links.leave.insert(a, Leave::Into(b));
            }
        }
    }

    pub fn cancel(&mut self, parts: &[&Expr]) {
        let ids: Vec<Id> = parts.iter().flat_map(|e| e.ids()).collect();
        for id in &ids {
            self.links.leave.insert(*id, Leave::Cancel(ids.clone()));
        }
    }

    /// Gives every part that comes or goes without a link the whole as its
    /// link, and drops links that turned out not to be needed.
    pub fn settle(&mut self, before: &Expr, after: &Expr) {
        let (old, new): (BTreeSet<Id>, BTreeSet<Id>) = (
            before.ids().into_iter().collect(),
            after.ids().into_iter().collect(),
        );
        self.links.leave.retain(|id, _| !new.contains(id));
        self.links.enter.retain(|id, _| new.contains(id));
        for e in before.all().into_iter().filter(|e| shows_content(e)) {
            if !new.contains(&e.id) {
                // it goes to the first part that came out of it, if one did
                let heir = after
                    .all()
                    .into_iter()
                    .find(|a| self.links.enter.get(&a.id) == Some(&e.id))
                    .map_or(after.id, |a| a.id);
                self.links.leave.entry(e.id).or_insert(Leave::Into(heir));
            }
        }
        for e in after.all().into_iter().filter(|e| shows_content(e)) {
            if !old.contains(&e.id) {
                self.links.enter.entry(e.id).or_insert(before.id);
            }
        }
    }
}

/// Several changes seen as one: each part is followed through the trees in
/// between, so that the stage can move straight from `before` to `after`.
pub fn compose(changes: &[Links], before: &Expr, after: &Expr) -> Links {
    let (old, new) = (before.ids(), after.ids());
    let mut out = Links::default();
    let back = |mut id: Id, from: usize| {
        for c in changes[..from].iter().rev() {
            id = c.enter.get(&id).copied().unwrap_or(id);
        }
        id
    };
    for e in after.all() {
        if !old.contains(&e.id) {
            let source = back(e.id, changes.len());
            let known = old.contains(&source);
            if known || shows_content(e) {
                out.enter.insert(e.id, if known { source } else { before.id });
            }
        }
    }
    for e in before.all() {
        if new.contains(&e.id) {
            continue;
        }
        let mut id = e.id;
        let mut moved = false;
        let mut end = None;
        for (i, c) in changes.iter().enumerate() {
            match c.leave.get(&id) {
                Some(Leave::Into(t)) => {
                    id = *t;
                    moved = true;
                }
                Some(Leave::Cancel(ids)) => {
                    let mut group: Vec<Id> = ids.iter().map(|id| back(*id, i)).collect();
                    group.retain(|id| old.contains(id));
                    group.push(e.id);
                    group.sort_unstable();
                    group.dedup();
                    end = Some(Leave::Cancel(group));
                    break;
                }
                None => {}
            }
        }
        if let Some(l) = end {
            out.leave.insert(e.id, l);
        } else if moved || shows_content(e) {
            let target = if new.contains(&id) { id } else { after.id };
            out.leave.insert(e.id, Leave::Into(target));
        }
    }
    out
}
