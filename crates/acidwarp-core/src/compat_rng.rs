#[derive(Debug, Clone, Copy)]
pub struct MsvcRand {
    state: u32,
}

impl MsvcRand {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next_rand15(&mut self) -> i32 {
        self.state = self.state.wrapping_mul(214013).wrapping_add(2531011);
        ((self.state >> 16) & 0x7fff) as i32
    }

    pub fn random_mod(&mut self, n: i32) -> i32 {
        if n <= 0 {
            0
        } else {
            self.next_rand15() % n
        }
    }
}

pub fn shuffled_list(rng: &mut MsvcRand, size: usize) -> Vec<i32> {
    let mut list = vec![-1; size];
    for entry_num in 0..size as i32 {
        let mut r;
        loop {
            r = rng.random_mod(size as i32) as usize;
            if list[r] == -1 {
                break;
            }
        }
        list[r] = entry_num;
    }
    list
}
