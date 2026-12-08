/// Q-FLOW Dual-Epoch Runqueue Implementation

pub const QUEUE_CAPACITY: usize = 16;
pub const NUM_TIERS: usize = 5;

#[derive(Copy, Clone)]
pub struct FilamentQueue {
    entries: [u64; QUEUE_CAPACITY],
    head: usize,
    tail: usize,
    count: usize,
}

impl FilamentQueue {
    pub const fn new() -> Self {
        Self {
            entries: [0; QUEUE_CAPACITY],
            head: 0,
            tail: 0,
            count: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn is_full(&self) -> bool {
        self.count >= QUEUE_CAPACITY
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn push(&mut self, filament_id: u64) -> Result<(), &'static str> {
        if self.is_full() {
            return Err("ERR_QUEUE_OVERFLOW");
        }
        self.entries[self.tail] = filament_id;
        self.tail = (self.tail + 1) % QUEUE_CAPACITY;
        self.count += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<u64> {
        if self.is_empty() {
            None
        } else {
            let id = self.entries[self.head];
            self.head = (self.head + 1) % QUEUE_CAPACITY;
            self.count -= 1;
            Some(id)
        }
    }
}

pub struct EpochQueues {
    pub tiers: [FilamentQueue; NUM_TIERS],
}

impl EpochQueues {
    pub const fn new() -> Self {
        Self {
            tiers: [
                FilamentQueue::new(),
                FilamentQueue::new(),
                FilamentQueue::new(),
                FilamentQueue::new(),
                FilamentQueue::new(),
            ],
        }
    }

    pub fn is_empty(&self) -> bool {
        for t in 0..NUM_TIERS {
            if !self.tiers[t].is_empty() {
                return false;
            }
        }
        true
    }

    pub fn total_count(&self) -> usize {
        let mut sum = 0;
        for t in 0..NUM_TIERS {
            sum += self.tiers[t].len();
        }
        sum
    }

    pub fn push(&mut self, tier: usize, id: u64) -> Result<(), &'static str> {
        if tier >= NUM_TIERS {
            return Err("ERR_INVALID_TIER");
        }
        self.tiers[tier].push(id)
    }

    pub fn pop_highest(&mut self) -> Option<(usize, u64)> {
        for tier in 0..NUM_TIERS {
            if let Some(id) = self.tiers[tier].pop() {
                return Some((tier, id));
            }
        }
        None
    }
}
