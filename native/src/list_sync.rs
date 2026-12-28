//! The smallest set of changes that turns one list of rows into another, so
//! the chat list keeps its drawn rows when a chat moves to the top.

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Drop the row at this index.
    Remove(usize),
    /// Put the new list's row `.0` at the same index.
    Insert(usize),
}

/// More steps than this and rebuilding the list is cheaper.
const MAX_STEPS: usize = 48;

/// Steps, applied in order, that turn `old` into `new`; `None` when the lists
/// differ too much (or an ID repeats) and a rebuild is the better choice.
pub fn plan(old: &[i64], new: &[i64]) -> Option<Vec<Step>> {
    let wanted: HashSet<i64> = new.iter().copied().collect();
    if wanted.len() != new.len() {
        return None;
    }
    let mut steps = Vec::new();
    let mut rows = old.to_vec();
    for index in (0..rows.len()).rev() {
        if !wanted.contains(&rows[index]) {
            rows.remove(index);
            steps.push(Step::Remove(index));
            if steps.len() > MAX_STEPS {
                return None;
            }
        }
    }
    for (index, id) in new.iter().enumerate() {
        if rows.get(index) == Some(id) {
            continue;
        }
        // A row that moved down is dropped here and put back further on; one
        // that moved up is taken from below. The shorter way is tried first.
        if rows.get(index + 1) == Some(id) {
            rows.remove(index);
            steps.push(Step::Remove(index));
        } else {
            if let Some(from) = rows.iter().skip(index).position(|row| row == id) {
                rows.remove(index + from);
                steps.push(Step::Remove(index + from));
            }
            rows.insert(index, *id);
            steps.push(Step::Insert(index));
        }
        if steps.len() > MAX_STEPS {
            return None;
        }
    }
    (rows == new).then_some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(old: &[i64], new: &[i64]) -> Option<usize> {
        let steps = plan(old, new)?;
        let mut rows = old.to_vec();
        for step in &steps {
            match *step {
                Step::Remove(index) => {
                    rows.remove(index);
                }
                Step::Insert(index) => rows.insert(index, new[index]),
            }
        }
        assert_eq!(rows, new);
        Some(steps.len())
    }

    #[test]
    fn unchanged_lists_need_nothing() {
        assert_eq!(apply(&[1, 2, 3], &[1, 2, 3]), Some(0));
        assert_eq!(apply(&[], &[]), Some(0));
    }

    #[test]
    fn a_new_message_moves_one_row() {
        let old: Vec<i64> = (0..500).collect();
        let mut new = old.clone();
        let chat = new.remove(300);
        new.insert(0, chat);
        assert_eq!(apply(&old, &new), Some(2));
        // And back down.
        assert_eq!(apply(&new, &old), Some(2));
    }

    #[test]
    fn rows_come_and_go() {
        assert_eq!(apply(&[1, 2, 3, 4], &[1, 4]), Some(2));
        assert_eq!(apply(&[1, 4], &[9, 1, 2, 4, 5]), Some(3));
        assert_eq!(apply(&[1, 2, 3], &[]), Some(3));
    }

    #[test]
    fn very_different_lists_are_rebuilt() {
        let old: Vec<i64> = (0..200).collect();
        let new: Vec<i64> = (1000..1200).collect();
        assert_eq!(plan(&old, &new), None);
        assert_eq!(plan(&[1, 2], &[1, 1]), None);
    }

    #[test]
    fn shuffles_end_up_right() {
        let mut seed = 7u64;
        for _ in 0..2000 {
            let mut next = |n: u64| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (seed >> 33) % n
            };
            let old: Vec<i64> = (0..next(20) as i64).collect();
            let mut new: Vec<i64> = old.iter().copied().filter(|_| next(4) > 0).collect();
            for i in (1..new.len()).rev() {
                new.swap(i, next(i as u64 + 1) as usize);
            }
            new.extend(100..100 + next(4) as i64);
            apply(&old, &new);
        }
    }
}
