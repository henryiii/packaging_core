use pyo3::prelude::*;


/// A Python module implemented in Rust. The name of this module must match
/// the `lib.name` setting in the `Cargo.toml`, else Python will not be able to
/// import the module.
#[pymodule]
mod _core {
    use std::collections::hash_map::DefaultHasher;
    use std::cmp::Ordering;
    use std::hash::{Hash, Hasher};

    use pyo3::class::basic::CompareOp;
    use pyo3::{exceptions::PyValueError, prelude::*, types::PyTuple};

    #[derive(Clone, Copy)]
    enum PreTag {
        A,
        B,
        Rc,
    }

    impl PreTag {
        fn as_str(self) -> &'static str {
            match self {
                Self::A => "a",
                Self::B => "b",
                Self::Rc => "rc",
            }
        }

        fn rank(self) -> u8 {
            match self {
                Self::A => 0,
                Self::B => 1,
                Self::Rc => 2,
            }
        }
    }

    #[derive(Clone, Eq, PartialEq, Hash)]
    enum LocalSegment {
        Alpha(String),
        Numeric(u64),
    }

    impl Ord for LocalSegment {
        fn cmp(&self, other: &Self) -> Ordering {
            match (self, other) {
                (Self::Numeric(left), Self::Numeric(right)) => left.cmp(right),
                (Self::Alpha(left), Self::Alpha(right)) => left.cmp(right),
                // PEP 440: lexicographic local segments sort before numeric segments.
                (Self::Alpha(_), Self::Numeric(_)) => Ordering::Less,
                (Self::Numeric(_), Self::Alpha(_)) => Ordering::Greater,
            }
        }
    }

    impl PartialOrd for LocalSegment {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    enum PreKey {
        NegInf,
        Value(u8, u64),
        Inf,
    }

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    enum PostKey {
        NegInf,
        Value(u64),
    }

    #[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    enum DevKey {
        Value(u64),
        Inf,
    }

    fn trim_release(release: &[u64]) -> &[u64] {
        let mut end = release.len();
        while end > 0 && release[end - 1] == 0 {
            end -= 1;
        }
        &release[..end]
    }

    fn parse_local_segments(local: &str) -> Vec<LocalSegment> {
        local
            .split('.')
            .map(|part| {
                if part.bytes().all(|b| b.is_ascii_digit()) {
                    LocalSegment::Numeric(part.parse::<u64>().unwrap_or(u64::MAX))
                } else {
                    LocalSegment::Alpha(part.to_string())
                }
            })
            .collect()
    }

    const PRE_LABELS: [(&[u8], PreTag); 8] = [
        (b"preview", PreTag::Rc),
        (b"alpha", PreTag::A),
        (b"beta", PreTag::B),
        (b"pre", PreTag::Rc),
        (b"rc", PreTag::Rc),
        (b"a", PreTag::A),
        (b"b", PreTag::B),
        (b"c", PreTag::Rc),
    ];

    const POST_LABELS: [(&[u8], &str); 3] = [(b"post", "post"), (b"rev", "post"), (b"r", "post")];

    fn starts_with_ci(bytes: &[u8], i: usize, pattern: &[u8]) -> bool {
        if i + pattern.len() > bytes.len() {
            return false;
        }
        bytes[i..i + pattern.len()]
            .iter()
            .zip(pattern.iter())
            .all(|(left, right)| left.to_ascii_lowercase() == *right)
    }

    fn parse_digits(bytes: &[u8], mut i: usize) -> Option<(u64, usize)> {
        let start = i;
        let mut value = 0u64;

        while i < bytes.len() {
            let b = bytes[i];
            if !b.is_ascii_digit() {
                break;
            }
            let digit = (b - b'0') as u64;
            value = value.checked_mul(10)?.checked_add(digit)?;
            i += 1;
        }

        if i == start {
            return None;
        }

        Some((value, i))
    }

    fn consume_optional_sep(bytes: &[u8], i: usize) -> usize {
        if i < bytes.len() {
            let b = bytes[i];
            if b == b'.' || b == b'_' || b == b'-' {
                return i + 1;
            }
        }
        i
    }

    fn parse_label<T: Copy>(bytes: &[u8], i: usize, labels: &[(&[u8], T)]) -> Option<(T, usize)> {
        labels.iter().find_map(|(label, canonical)| {
            starts_with_ci(bytes, i, label).then_some((*canonical, i + label.len()))
        })
    }

    fn parse_optional_number(bytes: &[u8], i: usize) -> (u64, usize) {
        let n_i = consume_optional_sep(bytes, i);
        if let Some((n, parsed_i)) = parse_digits(bytes, n_i) {
            (n, parsed_i)
        } else {
            (0, n_i)
        }
    }

    #[pyclass]
    pub struct Version {
        normalized: String,
        epoch: u64,
        release: Vec<u64>,
        pre_tag: Option<PreTag>,
        pre_num: Option<u64>,
        post_num: Option<u64>,
        dev_num: Option<u64>,
        local: Option<String>,
    }

    impl Version {
        fn pre_key(&self) -> PreKey {
            if self.pre_tag.is_none() && self.post_num.is_none() && self.dev_num.is_some() {
                return PreKey::NegInf;
            }

            match self.pre_tag {
                Some(tag) => PreKey::Value(tag.rank(), self.pre_num.unwrap_or(0)),
                None => PreKey::Inf,
            }
        }

        fn post_key(&self) -> PostKey {
            self.post_num.map_or(PostKey::NegInf, PostKey::Value)
        }

        fn dev_key(&self) -> DevKey {
            self.dev_num.map_or(DevKey::Inf, DevKey::Value)
        }

        fn cmp_local(&self, other: &Self) -> Ordering {
            match (&self.local, &other.local) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Less,
                (Some(_), None) => Ordering::Greater,
                (Some(left), Some(right)) => {
                    let left_parts = parse_local_segments(left);
                    let right_parts = parse_local_segments(right);
                    for (l, r) in left_parts.iter().zip(right_parts.iter()) {
                        let cmp = l.cmp(r);
                        if cmp != Ordering::Equal {
                            return cmp;
                        }
                    }
                    left_parts.len().cmp(&right_parts.len())
                }
            }
        }

        fn cmp_version(&self, other: &Self) -> Ordering {
            let epoch_cmp = self.epoch.cmp(&other.epoch);
            if epoch_cmp != Ordering::Equal {
                return epoch_cmp;
            }

            let release_cmp = trim_release(&self.release).cmp(trim_release(&other.release));
            if release_cmp != Ordering::Equal {
                return release_cmp;
            }

            let pre_cmp = self.pre_key().cmp(&other.pre_key());
            if pre_cmp != Ordering::Equal {
                return pre_cmp;
            }

            let post_cmp = self.post_key().cmp(&other.post_key());
            if post_cmp != Ordering::Equal {
                return post_cmp;
            }

            let dev_cmp = self.dev_key().cmp(&other.dev_key());
            if dev_cmp != Ordering::Equal {
                return dev_cmp;
            }

            self.cmp_local(other)
        }
    }

    #[pymethods]
    impl Version {
        #[new]
        pub fn new(version: &str) -> PyResult<Self> {
            let version = version.trim();
            let bytes = version.as_bytes();
            let mut i = 0usize;

            if i < bytes.len() && (bytes[i] == b'v' || bytes[i] == b'V') {
                i = 1;
            }

            let mut epoch = 0;
            if let Some((epoch_u64, next_i)) = parse_digits(bytes, i) {
                if next_i < bytes.len() && bytes[next_i] == b'!' {
                    epoch = epoch_u64;
                    i = next_i + 1;
                }
            }

            let mut release = Vec::new();
            let (first_release, mut next_i) = parse_digits(bytes, i)
                .ok_or_else(|| PyValueError::new_err("invalid version: expected release segment"))?;
            release.push(first_release);
            i = next_i;

            while i < bytes.len() && bytes[i] == b'.' {
                next_i = i + 1;
                if let Some((part, parsed_i)) = parse_digits(bytes, next_i) {
                    release.push(part);
                    i = parsed_i;
                } else {
                    break;
                }
            }

            let mut pre_tag = None;
            let mut pre_num = None;
            let pre_start = i;
            let pre_with_sep = consume_optional_sep(bytes, i);
            if let Some((label, label_end)) = parse_label(bytes, pre_with_sep, &PRE_LABELS) {
                let (num, n_i) = parse_optional_number(bytes, label_end);
                pre_tag = Some(label);
                pre_num = Some(num);
                i = n_i;
            } else {
                i = pre_start;
            }

            let mut post_num = None;
            let post_start = i;
            if i < bytes.len() && bytes[i] == b'-' {
                if let Some((n, parsed_i)) = parse_digits(bytes, i + 1) {
                    post_num = Some(n);
                    i = parsed_i;
                }
            }
            if post_num.is_none() {
                let post_with_sep = consume_optional_sep(bytes, post_start);
                if let Some((_label, label_end)) = parse_label(bytes, post_with_sep, &POST_LABELS) {
                    let (num, n_i) = parse_optional_number(bytes, label_end);
                    post_num = Some(num);
                    i = n_i;
                }
            }

            let mut dev_num = None;
            let dev_start = i;
            let dev_with_sep = consume_optional_sep(bytes, i);
            if starts_with_ci(bytes, dev_with_sep, b"dev") {
                let (num, n_i) = parse_optional_number(bytes, dev_with_sep + 3);
                dev_num = Some(num);
                i = n_i;
            } else {
                i = dev_start;
            }

            let mut local = None;
            if i < bytes.len() && bytes[i] == b'+' {
                i += 1;
                let local_start = i;
                let mut seg_len = 0usize;
                while i < bytes.len() {
                    let b = bytes[i];
                    if b.is_ascii_alphanumeric() {
                        seg_len += 1;
                        i += 1;
                        continue;
                    }
                    if b == b'.' || b == b'_' || b == b'-' {
                        if seg_len == 0 {
                            return Err(PyValueError::new_err(
                                "invalid version: local segment cannot be empty",
                            ));
                        }
                        seg_len = 0;
                        i += 1;
                        continue;
                    }
                    break;
                }
                if seg_len == 0 || i == local_start {
                    return Err(PyValueError::new_err(
                        "invalid version: local version is malformed",
                    ));
                }

                let parsed_local = version[local_start..i]
                    .chars()
                    .map(|ch| match ch {
                        '_' | '-' => '.',
                        _ => ch.to_ascii_lowercase(),
                    })
                    .collect::<String>();
                local = Some(parsed_local);
            }

            if i != bytes.len() {
                return Err(PyValueError::new_err("invalid version"));
            }

            let release_str = release
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(".");

            let mut public = if epoch == 0 {
                release_str.clone()
            } else {
                format!("{epoch}!{release_str}")
            };

            if let Some(tag) = pre_tag {
                let n = pre_num.unwrap_or(0);
                public.push_str(tag.as_str());
                public.push_str(&n.to_string());
            }

            if let Some(n) = post_num {
                public.push_str(".post");
                public.push_str(&n.to_string());
            }

            if let Some(n) = dev_num {
                public.push_str(".dev");
                public.push_str(&n.to_string());
            }

            let normalized = if let Some(local_value) = &local {
                format!("{public}+{local_value}")
            } else {
                public.clone()
            };

            Ok(Self {
                normalized,
                epoch,
                release,
                pre_tag,
                pre_num,
                post_num,
                dev_num,
                local,
            })
        }
        #[getter]
        pub fn epoch(&self) -> u64 {
            self.epoch
        }

        #[getter]
        pub fn release<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
            PyTuple::new(py, self.release.iter().copied())
        }

        #[getter]
        pub fn pre(&self) -> Option<(String, u64)> {
            self.pre_tag
                .map(|tag| (tag.as_str().to_string(), self.pre_num.unwrap_or(0)))
        }

        #[getter]
        pub fn post(&self) -> Option<u64> {
            self.post_num
        }

        #[getter]
        pub fn dev(&self) -> Option<u64> {
            self.dev_num
        }

        #[getter]
        pub fn local(&self) -> Option<&str> {
            self.local.as_deref()
        }

        #[getter]
        pub fn public(&self) -> String {
            self.normalized
                .split_once('+')
                .map_or_else(|| self.normalized.clone(), |(public, _)| public.to_string())
        }

        #[getter]
        pub fn base_version(&self) -> String {
            let release_str = self
                .release
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(".");
            if self.epoch == 0 {
                release_str
            } else {
                format!("{}!{}", self.epoch, release_str)
            }
        }

        #[getter]
        pub fn is_prerelease(&self) -> bool {
            self.pre_tag.is_some() || self.dev_num.is_some()
        }

        #[getter]
        pub fn is_postrelease(&self) -> bool {
            self.post_num.is_some()
        }

        #[getter]
        pub fn is_devrelease(&self) -> bool {
            self.dev_num.is_some()
        }

        #[getter]
        pub fn major(&self) -> u64 {
            self.release.first().copied().unwrap_or(0)
        }

        #[getter]
        pub fn minor(&self) -> u64 {
            self.release.get(1).copied().unwrap_or(0)
        }

        #[getter]
        pub fn micro(&self) -> u64 {
            self.release.get(2).copied().unwrap_or(0)
        }

        pub fn __str__(&self) -> &str {
            &self.normalized
        }

        pub fn __repr__(&self) -> String {
            format!("<Version('{}')>", self.normalized)
        }

        pub fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
            let cmp = self.cmp_version(other);
            match op {
                CompareOp::Lt => cmp == Ordering::Less,
                CompareOp::Le => cmp != Ordering::Greater,
                CompareOp::Eq => cmp == Ordering::Equal,
                CompareOp::Ne => cmp != Ordering::Equal,
                CompareOp::Gt => cmp == Ordering::Greater,
                CompareOp::Ge => cmp != Ordering::Less,
            }
        }

        pub fn __hash__(&self) -> isize {
            let mut hasher = DefaultHasher::new();
            self.epoch.hash(&mut hasher);
            trim_release(&self.release).hash(&mut hasher);
            self.pre_key().hash(&mut hasher);
            self.post_key().hash(&mut hasher);
            self.dev_key().hash(&mut hasher);

            match &self.local {
                None => 0u8.hash(&mut hasher),
                Some(local) => {
                    1u8.hash(&mut hasher);
                    parse_local_segments(local).hash(&mut hasher);
                }
            }

            hasher.finish() as isize
        }
    }
}
