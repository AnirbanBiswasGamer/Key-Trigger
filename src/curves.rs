use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResponseCurveType {
    Linear = 0,
    SmoothStep = 1,
    SmootherStep = 2,
    Exponential = 3,
    #[default]
    Progressive = 4,
    Aggressive = 5,
    Custom = 6,
}

impl ResponseCurveType {
    pub const ALL: [ResponseCurveType; 7] = [
        Self::Linear,
        Self::SmoothStep,
        Self::SmootherStep,
        Self::Exponential,
        Self::Progressive,
        Self::Aggressive,
        Self::Custom,
    ];

    pub fn from_index(idx: i64) -> Self {
        match idx {
            0 => Self::Linear,
            1 => Self::SmoothStep,
            2 => Self::SmootherStep,
            3 => Self::Exponential,
            4 => Self::Progressive,
            5 => Self::Aggressive,
            6 => Self::Custom,
            _ => Self::Progressive,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::SmoothStep => "SmoothStep",
            Self::SmootherStep => "SmootherStep",
            Self::Exponential => "Exponential",
            Self::Progressive => "Progressive",
            Self::Aggressive => "Aggressive",
            Self::Custom => "Custom",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Linear => "Constant 1:1 acceleration rate",
            Self::SmoothStep => "S-Curve: Smooth launch and gentle max transition",
            Self::SmootherStep => "Ultra S-Curve: Extra gentle launch and soft plateau",
            Self::Exponential => "Soft initial touch for grip, explosive top end",
            Self::Progressive => "Balanced realistic automotive pedal curve",
            Self::Aggressive => "Quick initial bite tapering toward full throttle",
            Self::Custom => "Custom Interactive Bézier: Drag handles P1 & P2 to sculpt response",
        }
    }
}

// Compatible with existing C# settings.json (serialized as integers 0..6, also accepts string names)
impl Serialize for ResponseCurveType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

impl<'de> Deserialize<'de> for ResponseCurveType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CurveVisitor;
        impl<'de> serde::de::Visitor<'de> for CurveVisitor {
            type Value = ResponseCurveType;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("curve type integer (0-6) or string name")
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(ResponseCurveType::from_index(v))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(ResponseCurveType::from_index(v as i64))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                let c = match v.to_ascii_lowercase().as_str() {
                    "linear" => ResponseCurveType::Linear,
                    "smoothstep" => ResponseCurveType::SmoothStep,
                    "smootherstep" => ResponseCurveType::SmootherStep,
                    "exponential" => ResponseCurveType::Exponential,
                    "progressive" => ResponseCurveType::Progressive,
                    "aggressive" => ResponseCurveType::Aggressive,
                    "custom" => ResponseCurveType::Custom,
                    _ => ResponseCurveType::Progressive,
                };
                Ok(c)
            }
        }
        deserializer.deserialize_any(CurveVisitor)
    }
}

pub fn evaluate(
    curve: ResponseCurveType,
    t: f64,
    p1x: f64,
    p1y: f64,
    p2x: f64,
    p2y: f64,
) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    match curve {
        ResponseCurveType::Linear => t,
        ResponseCurveType::SmoothStep => t * t * (3.0 - 2.0 * t),
        ResponseCurveType::SmootherStep => t * t * t * (t * (t * 6.0 - 15.0) + 10.0),
        ResponseCurveType::Exponential => t * t,
        ResponseCurveType::Progressive => t.powf(1.5),
        ResponseCurveType::Aggressive => t.sqrt(),
        ResponseCurveType::Custom => evaluate_cubic_bezier(t, p1x, p1y, p2x, p2y),
    }
}

pub fn evaluate_cubic_bezier(t: f64, p1x: f64, p1y: f64, p2x: f64, p2y: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    let p1x = p1x.clamp(0.01, 0.99);
    let p2x = p2x.clamp(0.01, 0.99);
    let p1y = p1y.clamp(0.0, 1.0);
    let p2y = p2y.clamp(0.0, 1.0);

    let mut low = 0.0;
    let mut high = 1.0;
    let mut s = t;

    for _ in 0..14 {
        s = (low + high) * 0.5;
        let om = 1.0 - s;
        let x = 3.0 * om * om * s * p1x + 3.0 * om * s * s * p2x + s * s * s;
        if x < t {
            low = s;
        } else {
            high = s;
        }
    }

    let om = 1.0 - s;
    let y = 3.0 * om * om * s * p1y + 3.0 * om * s * s * p2y + s * s * s;
    y.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_clamped() {
        for c in ResponseCurveType::ALL {
            assert_eq!(evaluate(c, 0.0, 0.35, 0.15, 0.65, 0.85), 0.0);
            assert_eq!(evaluate(c, -0.5, 0.35, 0.15, 0.65, 0.85), 0.0);
            assert_eq!(evaluate(c, 1.0, 0.35, 0.15, 0.65, 0.85), 1.0);
            assert_eq!(evaluate(c, 1.5, 0.35, 0.15, 0.65, 0.85), 1.0);
        }
    }

    #[test]
    fn linear_and_curves_monotonic() {
        assert!((evaluate(ResponseCurveType::Linear, 0.5, 0.35, 0.15, 0.65, 0.85) - 0.5).abs() < 1e-9);
        for c in ResponseCurveType::ALL {
            let mut prev = 0.0;
            for i in 1..=20 {
                let t = i as f64 / 20.0;
                let y = evaluate(c, t, 0.35, 0.15, 0.65, 0.85);
                assert!(y >= prev - 1e-6, "curve {c:?} not monotonic at t={t}");
                prev = y;
            }
        }
    }

    #[test]
    fn serde_accepts_int_and_string() {
        let a: ResponseCurveType = serde_json::from_str("4").unwrap();
        assert_eq!(a, ResponseCurveType::Progressive);
        let b: ResponseCurveType = serde_json::from_str("\"SmoothStep\"").unwrap();
        assert_eq!(b, ResponseCurveType::SmoothStep);
        assert_eq!(serde_json::to_string(&ResponseCurveType::Custom).unwrap(), "6");
    }
}
