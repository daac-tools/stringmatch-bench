// Use one xorshift64 stream for the haystack and all four pattern sets.
pub fn random_datasets() -> (Vec<u8>, impl Iterator<Item = Vec<Vec<u8>>>) {
    let mut seed = 123456789u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 32) as u32
    };
    let haystack = (0..256 * 1024).map(|_| next() as u8).collect();
    let datasets = [1000, 5000, 20000, 200000].into_iter().map(move |n| {
        let mut patterns = (0..n)
            .map(|_| (0..4 + next() % 9).map(|_| next() as u8).collect())
            .collect::<Vec<Vec<u8>>>();
        patterns.sort_unstable();
        patterns
    });
    (haystack, datasets)
}
