//! Initial native runtime primitives. No editor or sandbox integration yet.
#![deny(unsafe_op_in_unsafe_fn)]

pub const ABI_VERSION: u32 = 1;

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FrameClock {
    pub frame: u64,
    pub elapsed_ns: u64,
}

impl FrameClock {
    pub fn advance(&mut self, delta_ns: u64) -> bool {
        match (self.frame.checked_add(1), self.elapsed_ns.checked_add(delta_ns)) {
            (Some(frame), Some(elapsed_ns)) => {
                *self = Self { frame, elapsed_ns };
                true
            }
            _ => false,
        }
    }
}

#[no_mangle]
pub extern "C" fn lumenion_abi_version() -> u32 {
    ABI_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_advances() {
        let mut clock = FrameClock::default();
        assert!(clock.advance(16_000_000));
        assert_eq!(clock.frame, 1);
        assert_eq!(clock.elapsed_ns, 16_000_000);
    }

    #[test]
    fn overflow_leaves_state_unchanged() {
        let mut clock = FrameClock {
            frame: 4,
            elapsed_ns: u64::MAX,
        };
        assert!(!clock.advance(1));
        assert_eq!(clock.frame, 4);
        assert_eq!(clock.elapsed_ns, u64::MAX);
        clock.frame = u64::MAX;
        assert!(!clock.advance(0));
    }

    #[test]
    fn abi_is_stable() {
        assert_eq!(lumenion_abi_version(), 1);
    }
}
