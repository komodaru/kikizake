//! Independent suite work, collected in input order. The order is part of
//! coverage evidence (first examples and the ordered suite report).
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) fn map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4).min(items.len());
    if workers <= 1 {
        return items.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let mut threads = Vec::new();
        for _ in 0..workers {
            let (next, f) = (&next, &f);
            threads.push(scope.spawn(move || {
                let mut results = Vec::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    results.push((i, f(item)));
                }
                results
            }));
        }
        let mut results = Vec::with_capacity(items.len());
        for thread in threads {
            match thread.join() {
                Ok(part) => results.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        results.sort_unstable_by_key(|(i, _)| *i);
        results.into_iter().map(|(_, result)| result).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_registry_order_and_every_item() {
        let input: Vec<_> = (0..1000u32).collect();
        let output = map(&input, |n| n.wrapping_mul(3));
        assert_eq!(output, input.iter().map(|n| n.wrapping_mul(3)).collect::<Vec<_>>());
        assert!(map::<u32, u32>(&[], |n| *n).is_empty());
    }
}
