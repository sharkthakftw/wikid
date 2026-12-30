use crate::feed::profile::FeedProfile;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

static RNG_STATE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct FeedItem {
    pub title: String,
    pub short_description: Option<String>,
    pub snippet: String,
    pub categories: Vec<String>,
    pub is_liked: bool,
}

pub enum SelectionStrategy {
    WeightedCategory,
    TopCategory,
    RandomExploration,
}

pub fn rand_u64() -> u64 {
    let prev = RNG_STATE.fetch_add(0x9e3779b97f4a7c15, Ordering::Relaxed);
    let mut z = if prev == 0 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1234567) as u64;
        let seed = (nanos ^ 0x517cc1b727220a95).wrapping_add(0x9e3779b97f4a7c15);
        RNG_STATE.store(seed.wrapping_add(0x9e3779b97f4a7c15), Ordering::Relaxed);
        seed
    } else {
        prev
    };
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn shuffle<T>(slice: &mut [T]) {
    for i in (1..slice.len()).rev() {
        let j = (rand_u64() as usize) % (i + 1);
        slice.swap(i, j);
    }
}

pub fn choose_strategy() -> SelectionStrategy {
    let roll = (rand_u64() % 100) as u8;
    if roll < 40 {
        SelectionStrategy::WeightedCategory
    } else if roll < 82 {
        SelectionStrategy::TopCategory
    } else {
        SelectionStrategy::RandomExploration
    }
}

pub fn select_best_item(candidates: &mut Vec<FeedItem>, profile: &FeedProfile) -> Option<FeedItem> {
    let scores: Vec<i32> = candidates
        .iter()
        .map(|item| profile.score_for_categories(&item.categories))
        .collect();
    select_best_index(&scores, |score| *score).map(|idx| candidates.swap_remove(idx))
}

fn select_best_index<T>(candidates: &[T], score: impl Fn(&T) -> i32) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }

    match choose_strategy() {
        SelectionStrategy::RandomExploration => Some((rand_u64() as usize) % candidates.len()),
        SelectionStrategy::TopCategory => {
            let mut best_idx = 0;
            let mut best_score = i32::MIN;
            for (idx, item) in candidates.iter().enumerate() {
                let item_score = score(item);
                if item_score > best_score {
                    best_score = item_score;
                    best_idx = idx;
                }
            }
            Some(best_idx)
        }
        SelectionStrategy::WeightedCategory => {
            let weight = |item: &T| (score(item).max(0) as u64) + 1;
            let total_weight: u64 = candidates.iter().map(&weight).sum();
            if total_weight == 0 {
                return Some((rand_u64() as usize) % candidates.len());
            }
            let mut roll = rand_u64() % total_weight;
            let mut chosen_idx = 0;
            for (idx, item) in candidates.iter().enumerate() {
                let w = weight(item);
                if roll < w {
                    chosen_idx = idx;
                    break;
                }
                roll -= w;
            }
            Some(chosen_idx)
        }
    }
}

const REMOVED: usize = usize::MAX;

struct ScoredCandidate {
    item: FeedItem,
    score: i32,
    weight: u64,
    id: usize,
}

struct WeightedIndex {
    tree: Vec<u64>,
    len: usize,
    total: u64,
}

impl WeightedIndex {
    fn new<I: IntoIterator<Item = u64>>(weights: I) -> Self {
        let weights: Vec<u64> = weights.into_iter().collect();
        let len = weights.len();
        let total = weights.iter().sum();
        let mut tree = vec![0u64; len + 1];
        for (index, weight) in weights.into_iter().enumerate() {
            let idx = index + 1;
            tree[idx] += weight;
            let parent = idx + idx.isolate_lowest_one();
            if parent <= len {
                tree[parent] += tree[idx];
            }
        }
        Self { tree, len, total }
    }

    fn total(&self) -> u64 {
        self.total
    }

    fn add(&mut self, index: usize, value: u64) {
        self.total += value;
        let mut idx = index + 1;
        while idx < self.tree.len() {
            self.tree[idx] += value;
            idx += idx.isolate_lowest_one();
        }
    }

    fn sub(&mut self, index: usize, value: u64) {
        self.total -= value;
        let mut idx = index + 1;
        while idx < self.tree.len() {
            self.tree[idx] -= value;
            idx += idx.isolate_lowest_one();
        }
    }

    fn shrink(&mut self) {
        self.len = self.len.saturating_sub(1);
    }

    fn select(&self, mut roll: u64) -> usize {
        let mut idx = 0usize;
        let mut step = if self.len == 0 {
            0
        } else {
            1usize << (usize::BITS - 1 - self.len.leading_zeros())
        };
        while step > 0 {
            let next = idx + step;
            if next <= self.len && self.tree[next] <= roll {
                roll -= self.tree[next];
                idx = next;
            }
            step >>= 1;
        }
        idx.min(self.len.saturating_sub(1))
    }
}

pub fn rank_batch(
    mut candidates: Vec<FeedItem>,
    profile: &FeedProfile,
    read_articles: &HashSet<String>,
) -> Vec<FeedItem> {
    candidates.retain(|item| {
        let title_lower = item.title.to_lowercase();
        !title_lower.starts_with("portal:")
            && !title_lower.starts_with("category:")
            && !profile.seen_articles.contains(&item.title)
            && !read_articles.contains(&title_lower)
    });
    let mut slots: Vec<ScoredCandidate> = candidates
        .into_iter()
        .enumerate()
        .map(|(id, item)| {
            let score = profile.score_for_categories(&item.categories);
            ScoredCandidate {
                item,
                score,
                weight: (score.max(0) as u64) + 1,
                id,
            }
        })
        .collect();
    let len = slots.len();
    let mut positions: Vec<usize> = (0..len).collect();
    let mut heap: BinaryHeap<(i32, Reverse<usize>)> = slots
        .iter()
        .map(|candidate| (candidate.score, Reverse(candidate.id)))
        .collect();
    let mut weighted = WeightedIndex::new(slots.iter().map(|candidate| candidate.weight));
    let mut ranked = Vec::with_capacity(len);

    while !slots.is_empty() {
        let selected_idx = match choose_strategy() {
            SelectionStrategy::RandomExploration => (rand_u64() as usize) % slots.len(),
            SelectionStrategy::TopCategory => loop {
                match heap.pop() {
                    Some((_, Reverse(id))) if positions[id] != REMOVED => break positions[id],
                    Some(_) => continue,
                    None => break (rand_u64() as usize) % slots.len(),
                }
            },
            SelectionStrategy::WeightedCategory => {
                let total_weight = weighted.total();
                if total_weight == 0 {
                    (rand_u64() as usize) % slots.len()
                } else {
                    weighted.select(rand_u64() % total_weight)
                }
            }
        };

        let last_idx = slots.len() - 1;
        let removed = slots.swap_remove(selected_idx);
        let removed_weight = removed.weight;
        positions[removed.id] = REMOVED;
        ranked.push(removed.item);
        if selected_idx == last_idx {
            weighted.sub(selected_idx, removed_weight);
        } else {
            let moved = &slots[selected_idx];
            positions[moved.id] = selected_idx;
            weighted.sub(selected_idx, removed_weight);
            weighted.add(selected_idx, moved.weight);
            weighted.sub(last_idx, moved.weight);
        }
        weighted.shrink();
    }
    ranked
}
