pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

fn vec3_is_finite(v: Vec3) -> bool {
    v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
}

fn mat2_is_finite(a: Mat2) -> bool {
    a[0][0].is_finite()
        && a[0][1].is_finite()
        && a[1][0].is_finite()
        && a[1][1].is_finite()
}

fn vec3_dot(u: Vec3, v: Vec3) -> f64 {
    u[0] * v[0] + u[1] * v[1] + u[2] * v[2]
}

fn vec3_norm(v: Vec3) -> f64 {
    vec3_dot(v, v).sqrt()
}

fn vec3_add(u: Vec3, v: Vec3) -> Vec3 {
    [u[0] + v[0], u[1] + v[1], u[2] + v[2]]
}

fn vec3_sub(u: Vec3, v: Vec3) -> Vec3 {
    [u[0] - v[0], u[1] - v[1], u[2] - v[2]]
}

fn vec3_scale(s: f64, v: Vec3) -> Vec3 {
    [s * v[0], s * v[1], s * v[2]]
}

fn mat2_mul(a: Mat2, b: Mat2) -> Mat2 {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if !in_set([0.0, 0.0, 0.0]) {
        return false;
    }

    for &k in scalars {
        if !k.is_finite() {
            return false;
        }
    }

    let member_samples: Vec<Vec3> = samples
        .iter()
        .copied()
        .filter(|&v| vec3_is_finite(v) && in_set(v))
        .collect();

    for &u in &member_samples {
        for &v in &member_samples {
            let sum = vec3_add(u, v);
            if !vec3_is_finite(sum) || !in_set(sum) {
                return false;
            }
        }

        for &k in scalars {
            let scaled = vec3_scale(k, u);
            if !vec3_is_finite(scaled) || !in_set(scaled) {
                return false;
            }
        }
    }

    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    if !vec3_is_finite(v1) || !vec3_is_finite(v2) || !vec3_is_finite(v3) {
        return None;
    }

    // Langkah 1: e1 dari v1
    let n1 = vec3_norm(v1);
    if !n1.is_finite() || n1 <= EPS {
        return None;
    }
    let e1 = vec3_scale(1.0 / n1, v1);

    // Langkah 2: kurangi proyeksi v2 ke e1
    let proj_v2_e1 = vec3_dot(v2, e1);
    let u2 = vec3_sub(v2, vec3_scale(proj_v2_e1, e1));
    let n2 = vec3_norm(u2);
    if !n2.is_finite() || n2 <= EPS {
        return None;
    }
    let e2 = vec3_scale(1.0 / n2, u2);

    // Langkah 3: kurangi proyeksi v3 ke e1 dan e2
    let proj_v3_e1 = vec3_dot(v3, e1);
    let proj_v3_e2 = vec3_dot(v3, e2);
    let u3 = vec3_sub(
        vec3_sub(v3, vec3_scale(proj_v3_e1, e1)),
        vec3_scale(proj_v3_e2, e2),
    );
    let n3 = vec3_norm(u3);
    if !n3.is_finite() || n3 <= EPS {
        return None;
    }
    let e3 = vec3_scale(1.0 / n3, u3);

    Some([e1, e2, e3])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    mat2_mul(mat2_mul(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !mat2_is_finite(a) {
        return None;
    }

    let tr = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let mut disc = tr * tr - 4.0 * det;

    if !disc.is_finite() || !tr.is_finite() || !det.is_finite() {
        return None;
    }

    if disc.abs() <= EPS {
        disc = 0.0;
    } else if disc < -EPS {
        return None;
    }

    let sqrt_disc = disc.sqrt();
    let l1 = 0.5 * (tr - sqrt_disc);
    let l2 = 0.5 * (tr + sqrt_disc);

    if !l1.is_finite() || !l2.is_finite() {
        return None;
    }

    if l1 <= l2 {
        Some((l1, l2))
    } else {
        Some((l2, l1))
    }
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !mat2_is_finite(a) || !lambda.is_finite() {
        return None;
    }

    let m00 = a[0][0] - lambda;
    let m01 = a[0][1];
    let m10 = a[1][0];
    let m11 = a[1][1] - lambda;

    if !m00.is_finite() || !m11.is_finite() {
        return None;
    }

    // Periksa apakah lambda merupakan nilai eigen: det(A - lambda I) ≈ 0
    // Gunakan pendekatan stabil agar tidak mudah overflow untuk entri besar
    let row0_norm = m00.hypot(m01);
    let row1_norm = m10.hypot(m11);
    let scale = row0_norm.max(row1_norm);

    if scale <= EPS {
        // A - lambda I adalah matriks nol -> seluruh R^2 adalah ruang eigen
        return Some([1.0, 0.0]);
    }

    let det_scaled = (m00 / scale) * (m11 / scale) - (m01 / scale) * (m10 / scale);
    if !det_scaled.is_finite() || det_scaled.abs() > EPS {
        return None;
    }

    // Kandidat ortogonal terhadap baris 1 dan baris 2 (dinormalisasi dengan `scale`)
    let cand1 = [-m01 / scale, m00 / scale];
    let norm1 = cand1[0].hypot(cand1[1]);

    let cand2 = [-m11 / scale, m10 / scale];
    let norm2 = cand2[0].hypot(cand2[1]);

    let best = if norm1 >= norm2 { cand1 } else { cand2 };
    let norm = best[0].hypot(best[1]);

    if !norm.is_finite() || norm <= EPS {
        return None;
    }

    Some([best[0] / norm, best[1] / norm])
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !mat2_is_finite(a)
        || !lambda.is_finite()
        || !v[0].is_finite()
        || !v[1].is_finite()
        || !tol.is_finite()
        || tol < 0.0
    {
        return false;
    }

    let norm_v = v[0].hypot(v[1]);
    if !norm_v.is_finite() || norm_v <= EPS {
        return false;
    }

    let max_comp = v[0].abs().max(v[1].abs());
    if !max_comp.is_finite() || max_comp == 0.0 {
        return false;
    }

    // Normalisasi v dengan komponen terbesarnya agar tidak overflow saat k besar (mis. 4e307)
    let u0 = v[0] / max_comp;
    let u1 = v[1] / max_comp;
    let norm_u = u0.hypot(u1);

    let au0 = a[0][0] * u0 + a[0][1] * u1;
    let au1 = a[1][0] * u0 + a[1][1] * u1;

    let r0 = au0 - lambda * u0;
    let r1 = au1 - lambda * u1;
    let norm_r = r0.hypot(r1);

    if !norm_r.is_finite() || !norm_u.is_finite() {
        return false;
    }

    // ||A v - lambda v|| / ||v|| == ||A u - lambda u|| / ||u||
    norm_r <= tol * norm_u
}

#[cfg(test)]
mod tests;
