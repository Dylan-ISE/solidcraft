//! Diagnostic reproduction for issue #35092 (see diagnostics/issue-35092/README.md).
#![allow(clippy::unwrap_used)]
use std::io::Read as _;

use solidcore_ops::Body;

#[path = "../../solidcore/tests/support/solidcraft_fixes.rs"]
mod solidcraft_fixes;

fn all_fixes() {
    solidcore_ops::session::set_thread_fixes(solidcore::kernel::UpstreamFixes::NAMES.iter().copied())
        .unwrap();
}

/// The body in a `.smb` file (raw or gzipped).
fn smb(path: &str) -> Body {
    let mut raw = Vec::new();
    std::fs::File::open(path).unwrap().read_to_end(&mut raw).unwrap();
    let mut gz = Vec::new();
    if flate2::read::GzDecoder::new(&raw[..]).read_to_end(&mut gz).is_ok() && !gz.is_empty() {
        raw = gz;
    }
    Body::from_smb(raw, false).unwrap()
}

#[test]
fn repro_35092_union() {
    all_fixes();
    // The dumped operands of the failing SmApiBoolean call (see
    // diagnostics/issue-35092/README.md); S35092_A / S35092_B override.
    let a = std::env::var("S35092_A").unwrap_or_else(|_| {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../diagnostics/issue-35092/000000-SmApiBoolean-a.smb"
        )
        .to_string()
    });
    let b = std::env::var("S35092_B").unwrap_or_else(|_| {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../diagnostics/issue-35092/000000-SmApiBoolean-b.smb"
        )
        .to_string()
    });
    let a = smb(&a);
    let b = smb(&b);
    eprintln!("read operands");
    // Material layout around the common edge point, in the radial (XY) plane.
    let p0 = [13.200058871035967, -13.200510913454607, 11.3];
    let dirs: [(&str, [f64; 3]); 12] = [
        ("R+", [0.9968, 0.0793, 0.0]),
        ("R-", [-0.9968, -0.0793, 0.0]),
        ("Q+", [0.9888, 0.1495, 0.0]),
        ("Q-", [-0.9888, -0.1495, 0.0]),
        ("+x", [1.0, 0.0, 0.0]),
        ("-x", [-1.0, 0.0, 0.0]),
        ("+y", [0.0, 1.0, 0.0]),
        ("-y", [0.0, -1.0, 0.0]),
        ("bis+45", [0.7071, 0.7071, 0.0]),
        ("bis135", [-0.7071, 0.7071, 0.0]),
        ("bis225", [-0.7071, -0.7071, 0.0]),
        ("bis315", [0.7071, -0.7071, 0.0]),
    ];
    for (name, d) in dirs {
        let p = [
            p0[0] + 0.1 * d[0],
            p0[1] + 0.1 * d[1],
            p0[2],
        ];
        let ca = a.classify_point(p.into()).unwrap_or(solidcore_ops::PointClass::Outside);
        let cb = b.classify_point(p.into()).unwrap_or(solidcore_ops::PointClass::Outside);
        eprintln!("point {name}: a={ca:?} b={cb:?}");
    }
    let r = solidcore_ops::boolean::union_copies(&a, &b);
    match r {
        Ok(Some(u)) => eprintln!("union ok, volume {:?}", u.volume(1e-8).ok()),
        Ok(None) => eprintln!("union empty"),
        Err(e) => eprintln!("union refused: {e}"),
    }
}
