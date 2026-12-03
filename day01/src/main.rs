const NUL: u16 = '0' as u16;

fn main() {
    let mut buf = [0u8; 8096];
    let mut map = [0u8; 1000];

    let input = util::read_input(&mut buf);

    for i in (0..input.len()).step_by(4) {
        let num = (input[i] as u16 - NUL) * 100
            + (input[i + 1] as u16 - NUL) * 10
            + (input[i + 2] as u16 - NUL);
        map[num as usize] += 1;
    }
    
    let mut sorted = map.iter().enumerate()
        .skip(100)
        .filter(|&(_, &x)| x > 0)
        .collect::<Vec<_>>();

    sorted.sort_unstable_by_key(|&(_, &count)| count);

    let n = sorted.len();
    let lowest: u64 = (sorted[0].0 * sorted[1].0 * sorted[2].0) as u64;
    let highest: u64 = (sorted[n - 1].0 * sorted[n - 2].0 * sorted[n - 3].0) as u64;

    util::solve(highest, lowest);
}
