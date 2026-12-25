use serde::{Deserialize, Serialize};

/// Explicit telemetry representation preventing fake `0` fallbacks.
///
/// - `Value(T)`: Verified reading from hardware or kernel API.
/// - `Unavailable(String)`: Capability exists or was queried, but reading failed or timed out.
/// - `Unsupported`: Hardware or OS capability does not exist on this Mac (e.g. fans on fanless MacBook Air).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "value", rename_all = "snake_case")]
pub enum Metric<T> {
    Value(T),
    Unavailable(String),
    Unsupported,
}

impl<T> Metric<T> {
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Value(v) => Some(v),
            Self::Unavailable(_) | Self::Unsupported => None,
        }
    }

    pub fn into_value(self) -> Option<T> {
        match self {
            Self::Value(v) => Some(v),
            Self::Unavailable(_) | Self::Unsupported => None,
        }
    }

    pub fn is_value(&self) -> bool {
        matches!(self, Self::Value(_))
    }

    pub fn is_unavailable(&self) -> bool {
        matches!(self, Self::Unavailable(_))
    }

    pub fn is_unsupported(&self) -> bool {
        matches!(self, Self::Unsupported)
    }

    pub fn unavailable_reason(&self) -> Option<&str> {
        match self {
            Self::Unavailable(r) => Some(r.as_str()),
            Self::Value(_) | Self::Unsupported => None,
        }
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Metric<U> {
        match self {
            Self::Value(v) => Metric::Value(f(v)),
            Self::Unavailable(r) => Metric::Unavailable(r),
            Self::Unsupported => Metric::Unsupported,
        }
    }
}

impl<T: Copy> Metric<T> {
    pub fn copied_value(&self) -> Option<T> {
        match self {
            Self::Value(v) => Some(*v),
            Self::Unavailable(_) | Self::Unsupported => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metric_never_synthesizes_zero_when_unavailable_or_unsupported() {
        let ok: Metric<u32> = Metric::Value(1850);
        let unavail: Metric<u32> = Metric::Unavailable("AppleSMC key F0Ac unreadable".into());
        let unsup: Metric<u32> = Metric::Unsupported;

        assert_eq!(ok.copied_value(), Some(1850));
        assert!(ok.is_value());
        assert_eq!(unavail.copied_value(), None);
        assert!(unavail.is_unavailable());
        assert_eq!(
            unavail.unavailable_reason(),
            Some("AppleSMC key F0Ac unreadable")
        );
        assert_eq!(unsup.copied_value(), None);
        assert!(unsup.is_unsupported());
        assert_eq!(unsup.unavailable_reason(), None);
    }

    #[test]
    fn metric_map_preserves_state_and_reason() {
        let v = Metric::Value(42.0_f64).map(|c| c * 2.0);
        assert_eq!(v, Metric::Value(84.0));

        let u: Metric<f64> = Metric::Unavailable("timeout".into());
        assert_eq!(u.map(|c| c * 2.0), Metric::Unavailable("timeout".into()));

        let s: Metric<f64> = Metric::Unsupported;
        assert_eq!(s.map(|c| c * 2.0), Metric::Unsupported);
    }
}
