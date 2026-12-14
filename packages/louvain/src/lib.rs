//! Communities in a weighted graph, by Louvain's method: the same groups for the same graph.

use std::collections::BTreeMap;

/// How often items may be moved before the groups are taken as they are.
const ROUNDS: usize = 32;

/// How much each item is tied to each other one; the same both ways.
#[derive(Clone, Debug)]
pub struct Ties(Vec<BTreeMap<usize, f64>>);

impl Ties {
    /// No ties yet between `count` items.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self(vec![BTreeMap::new(); count])
    }

    /// Ties `one` and `other` by `weight` more.
    pub fn add(&mut self, one: usize, other: usize, weight: f64) {
        *self.0[one].entry(other).or_default() += weight;
        *self.0[other].entry(one).or_default() += weight;
    }

    /// The group of each item, numbered from 0 in the order of their first item.
    #[must_use]
    pub fn groups(mut self) -> Vec<usize> {
        let mut groups: Vec<usize> = (0..self.0.len()).collect();
        loop {
            let moved = number(&Moves::new(&self).settle());
            let count = moved.iter().max().map_or(0, |last| last + 1);
            if count == self.0.len() {
                return groups;
            }
            groups = groups.iter().map(|group| moved[*group]).collect();
            self = self.merge(&moved, count);
        }
    }

    /// The ties between groups, each now one item.
    fn merge(&self, groups: &[usize], count: usize) -> Self {
        let mut merged = Self::new(count);
        for (one, ties) in self.0.iter().enumerate() {
            for (other, weight) in ties {
                *merged.0[groups[one]].entry(groups[*other]).or_default() += weight;
            }
        }
        merged
    }
}

/// `groups` numbered from 0 in the order they appear.
fn number(groups: &[usize]) -> Vec<usize> {
    let mut numbers = BTreeMap::new();
    let mut number = |group: &usize| {
        let next = numbers.len();
        *numbers.entry(*group).or_insert(next)
    };
    groups.iter().map(&mut number).collect()
}

/// Items moving between groups.
struct Moves<'a> {
    ties: &'a Ties,
    /// All that ties each item.
    degrees: Vec<f64>,
    total: f64,
    groups: Vec<usize>,
    /// All that ties the items of each group.
    weights: Vec<f64>,
}

impl<'a> Moves<'a> {
    fn new(ties: &'a Ties) -> Self {
        let degrees: Vec<f64> = ties.0.iter().map(|ties| ties.values().sum()).collect();
        let total = degrees.iter().sum::<f64>().max(f64::MIN_POSITIVE);
        Self {
            ties,
            total,
            groups: (0..degrees.len()).collect(),
            weights: degrees.clone(),
            degrees,
        }
    }

    /// Moves every item to its best group until none gains by it.
    fn settle(mut self) -> Vec<usize> {
        for _ in 0..ROUNDS {
            let moved = (0..self.groups.len()).filter(|item| self.place(*item)).count();
            if moved == 0 {
                break;
            }
        }
        self.groups
    }

    /// Puts `item` in the group it is tied to most beyond chance; whether that is another.
    fn place(&mut self, item: usize) -> bool {
        let (own, degree) = (self.groups[item], self.degrees[item]);
        self.weights[own] -= degree;
        let mut ties = BTreeMap::from([(own, 0.0)]);
        for (other, weight) in self.ties.0[item].iter().filter(|(other, _)| **other != item) {
            *ties.entry(self.groups[*other]).or_default() += weight;
        }
        let gain = |group: usize, tie: f64| tie - degree * self.weights[group] / self.total;
        let mut best = (own, gain(own, ties[&own]));
        for (group, tie) in ties {
            let gain = gain(group, tie);
            if gain > best.1 + 1e-9 {
                best = (group, gain);
            }
        }
        self.groups[item] = best.0;
        self.weights[best.0] += degree;
        best.0 != own
    }
}

#[cfg(test)]
mod tests {
    use super::Ties;

    #[test]
    fn two_triangles_and_a_bridge() {
        let mut ties = Ties::new(7);
        for (one, other) in [(0, 1), (1, 2), (0, 2), (3, 4), (4, 5), (3, 5), (2, 3)] {
            ties.add(one, other, 1.0);
        }
        assert_eq!(ties.groups(), [0, 0, 0, 1, 1, 1, 2]);
    }
}
