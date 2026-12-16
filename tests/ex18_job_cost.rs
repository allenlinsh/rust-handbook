#[allow(dead_code, unused_variables)]
#[path = "../exercises/ex18_job_cost.rs"]
mod exercise;

use exercise::{batch_cost, Cost, Job};

#[test]
fn prices_one_job_in_cents() {
    let job = Job { units: 7, rate: 4 };
    assert_eq!(job.cost(), 28);
}

#[test]
fn uses_each_jobs_own_rate() {
    let jobs = [
        Job { units: 2, rate: 9 },
        Job { units: 0, rate: 3 },
        Job { units: 4, rate: 2 },
    ];
    assert_eq!(batch_cost(&jobs), 26);
}

#[test]
fn empty_batch_is_free() {
    assert_eq!(batch_cost::<Job>(&[]), 0);
}

#[test]
fn accepts_another_pricing_rule() {
    struct FlatFee;

    impl Cost for FlatFee {
        fn cost(&self) -> u64 {
            15
        }
    }

    assert_eq!(batch_cost(&[FlatFee, FlatFee]), 30);
}
