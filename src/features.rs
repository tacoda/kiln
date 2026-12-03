use laravel::feature::flag;
use laravel::lottery::Lottery;

use crate::models::User;

/// Beta runners run up to 8 build commands concurrently; the stable pool runs 4.
#[flag]
pub fn beta_runners(_user: &User) -> bool {
    Lottery::odds(1, 3).draw()
}

/// Sample 1 in 10 builds to persist every log line; other builds keep the last lines only.
#[flag]
pub fn verbose_logs(_user: &User) -> bool {
    Lottery::odds(1, 10).draw()
}
