// Larger plrust "user crate" fixture: dozens of pure functions using
// iterator chains, closures, generics, and ordinary trait impls, similar in
// shape to a realistic PL/Rust function body compiled through plrustc.
// Kept free of anything the plrust lint passes reject (no stdio, no fn
// pointers, no statics, no extern blocks, no manual autotrait impls).

pub struct Accumulator {
    total: i64,
    count: u64,
}

impl Accumulator {
    pub fn new() -> Self {
        Accumulator { total: 0, count: 0 }
    }

    pub fn push(&mut self, value: i64) {
        self.total += value;
        self.count += 1;
    }

    pub fn mean(&self) -> Option<f64> {
        if self.count == 0 {
            None
        } else {
            Some(self.total as f64 / self.count as f64)
        }
    }
}

impl Default for Accumulator {
    fn default() -> Self {
        Self::new()
    }
}

pub fn transform(values: &[i64], scale: i64, offset: i64) -> Vec<i64> {
    values.iter().map(|v| v * scale + offset).filter(|v| *v >= 0).collect()
}

pub fn windowed_sums(values: &[i64], width: usize) -> Vec<i64> {
    if width == 0 || values.len() < width {
        return Vec::new();
    }
    values.windows(width).map(|w| w.iter().sum()).collect()
}

pub fn histogram(values: &[i64], buckets: usize) -> Vec<u64> {
    let mut out = vec![0u64; buckets];
    if buckets == 0 {
        return out;
    }
    for v in values {
        let idx = v.unsigned_abs() as usize % buckets;
        out[idx] += 1;
    }
    out
}

pub fn dedup_sorted(values: &[i64]) -> Vec<i64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
}

pub fn zip_sum(a: &[i64], b: &[i64]) -> Vec<i64> {
    a.iter().zip(b.iter()).map(|(x, y)| x + y).collect()
}

pub fn running_max(values: &[i64]) -> Vec<i64> {
    let mut out = Vec::with_capacity(values.len());
    let mut current: Option<i64> = None;
    for v in values {
        current = Some(match current {
            None => *v,
            Some(m) => m.max(*v),
        });
        out.push(current.unwrap_or_default());
    }
    out
}

pub fn count_matching(values: &[String], needle: &str) -> usize {
    values.iter().filter(|s| s.contains(needle)).count()
}

pub fn join_upper(values: &[String]) -> String {
    values.iter().map(|s| s.to_uppercase()).collect::<Vec<_>>().join(",")
}

pub fn clamp_all(values: &[i64], lo: i64, hi: i64) -> Vec<i64> {
    values.iter().map(|v| (*v).clamp(lo, hi)).collect()
}

pub fn partition_evens(values: &[i64]) -> (Vec<i64>, Vec<i64>) {
    values.iter().partition(|v| *v % 2 == 0)
}

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

pub fn median(values: &[i64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid] as f64)
    } else {
        Some((sorted[mid - 1] as f64 + sorted[mid] as f64) / 2.0)
    }
}

pub fn group_lengths(values: &[String]) -> Vec<(usize, usize)> {
    let mut groups: Vec<(usize, usize)> = Vec::new();
    for v in values {
        let len = v.len();
        if let Some(entry) = groups.iter_mut().find(|(l, _)| *l == len) {
            entry.1 += 1;
        } else {
            groups.push((len, 1));
        }
    }
    groups.sort_unstable();
    groups
}

pub fn interleave(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut ai = a.iter();
    let mut bi = b.iter();
    loop {
        match (ai.next(), bi.next()) {
            (Some(x), Some(y)) => {
                out.push(*x);
                out.push(*y);
            }
            (Some(x), None) => out.push(*x),
            (None, Some(y)) => out.push(*y),
            (None, None) => break,
        }
    }
    out
}

pub fn prefix_sums(values: &[i64]) -> Vec<i64> {
    let mut out = Vec::with_capacity(values.len());
    let mut acc = 0i64;
    for v in values {
        acc += v;
        out.push(acc);
    }
    out
}

pub fn find_pairs(values: &[i64], target: i64) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    for (i, x) in values.iter().enumerate() {
        for y in values.iter().skip(i + 1) {
            if x + y == target {
                out.push((*x, *y));
            }
        }
    }
    out
}

pub fn normalize(values: &[f64]) -> Vec<f64> {
    let max = values.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
    if max == 0.0 {
        return values.to_vec();
    }
    values.iter().map(|v| v / max).collect()
}

pub fn rotate_left(values: &[i64], n: usize) -> Vec<i64> {
    if values.is_empty() {
        return Vec::new();
    }
    let n = n % values.len();
    values.iter().cycle().skip(n).take(values.len()).copied().collect()
}

pub fn char_frequencies(text: &str) -> Vec<(char, u64)> {
    let mut freq: Vec<(char, u64)> = Vec::new();
    for ch in text.chars() {
        if let Some(entry) = freq.iter_mut().find(|(c, _)| *c == ch) {
            entry.1 += 1;
        } else {
            freq.push((ch, 1));
        }
    }
    freq.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    freq
}
