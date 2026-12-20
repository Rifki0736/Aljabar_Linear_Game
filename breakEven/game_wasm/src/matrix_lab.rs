pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }

    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }

    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }

        let mut out = vec![0.0; self.rows * rhs.cols];
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a_ik = self.get(i, k);
                if a_ik.abs() <= EPS {
                    continue;
                }
                for j in 0..rhs.cols {
                    out[i * rhs.cols + j] += a_ik * rhs.get(k, j);
                }
            }
        }

        Some(Matrix::new(self.rows, rhs.cols, out))
    }

    pub fn transpose(&self) -> Matrix {
        let mut out = vec![0.0; self.cols * self.rows];
        for i in 0..self.rows {
            for j in 0..self.cols {
                out[j * self.rows + i] = self.get(i, j);
            }
        }
        Matrix::new(self.cols, self.rows, out)
    }

    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut work = self.clone();
        let mut sign = 1.0_f64;

        for col in 0..n {
            let mut pivot_row = col;
            let mut max_val = work.get(col, col).abs();
            for row in (col + 1)..n {
                let val = work.get(row, col).abs();
                if val > max_val {
                    max_val = val;
                    pivot_row = row;
                }
            }

            if max_val <= EPS {
                return Some(0.0);
            }

            if pivot_row != col {
                for j in col..n {
                    let tmp = work.get(col, j);
                    let pivot_val = work.get(pivot_row, j);
                    work.set(col, j, pivot_val);
                    work.set(pivot_row, j, tmp);
                }
                sign = -sign;
            }

            let pivot = work.get(col, col);
            for row in (col + 1)..n {
                let factor = work.get(row, col) / pivot;
                work.set(row, col, 0.0);
                for j in (col + 1)..n {
                    let updated = work.get(row, j) - factor * work.get(col, j);
                    work.set(row, j, updated);
                }
            }
        }

        let mut det = sign;
        for i in 0..n {
            det *= work.get(i, i);
        }

        if det.abs() <= EPS {
            Some(0.0)
        } else {
            Some(det)
        }
    }

    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut aug = vec![0.0; n * (2 * n)];
        for i in 0..n {
            for j in 0..n {
                aug[i * (2 * n) + j] = self.get(i, j);
            }
            aug[i * (2 * n) + (n + i)] = 1.0;
        }

        for col in 0..n {
            let mut pivot_row = col;
            let mut max_val = aug[col * (2 * n) + col].abs();
            for row in (col + 1)..n {
                let val = aug[row * (2 * n) + col].abs();
                if val > max_val {
                    max_val = val;
                    pivot_row = row;
                }
            }

            if max_val <= EPS {
                return None;
            }

            if pivot_row != col {
                for j in 0..(2 * n) {
                    let idx1 = col * (2 * n) + j;
                    let idx2 = pivot_row * (2 * n) + j;
                    aug.swap(idx1, idx2);
                }
            }

            let pivot = aug[col * (2 * n) + col];
            for j in 0..(2 * n) {
                aug[col * (2 * n) + j] /= pivot;
            }

            for row in 0..n {
                if row == col {
                    continue;
                }
                let factor = aug[row * (2 * n) + col];
                if factor.abs() <= EPS {
                    continue;
                }
                for j in 0..(2 * n) {
                    let sub = factor * aug[col * (2 * n) + j];
                    aug[row * (2 * n) + j] -= sub;
                }
            }
        }

        let mut inv_data = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                let val = aug[i * (2 * n) + (n + j)];
                inv_data[i * n + j] = if val.abs() <= EPS { 0.0 } else { val };
            }
        }

        Some(Matrix::new(n, n, inv_data))
    }

    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let m = self.rows;
        let n = self.cols;
        let mut a = self.data.clone();

        let mut rank = 0;
        let mut row = 0;

        for col in 0..n {
            if row >= m {
                break;
            }

            let mut pivot_row = row;
            let mut max_val = a[row * n + col].abs();
            for r in (row + 1)..m {
                let val = a[r * n + col].abs();
                if val > max_val {
                    max_val = val;
                    pivot_row = r;
                }
            }

            if max_val <= EPS {
                continue;
            }

            if pivot_row != row {
                for j in col..n {
                    a.swap(row * n + j, pivot_row * n + j);
                }
            }

            let pivot = a[row * n + col];
            for r in (row + 1)..m {
                let factor = a[r * n + col] / pivot;
                a[r * n + col] = 0.0;
                for j in (col + 1)..n {
                    a[r * n + j] -= factor * a[row * n + j];
                }
            }

            rank += 1;
            row += 1;
        }

        let nullity = n.saturating_sub(rank);
        (rank, nullity)
    }
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    assert_eq!(a.rows, b.len());

    let m = a.rows;
    let n = a.cols;
    let aug_cols = n + 1;
    let mut aug = vec![0.0; m * aug_cols];

    for i in 0..m {
        for j in 0..n {
            aug[i * aug_cols + j] = a.get(i, j);
        }
        aug[i * aug_cols + n] = b[i];
    }

    let mut pivot_cols = Vec::new();
    let mut row = 0;

    for col in 0..n {
        if row >= m {
            break;
        }

        let mut pivot_row = row;
        let mut max_val = aug[row * aug_cols + col].abs();
        for r in (row + 1)..m {
            let val = aug[r * aug_cols + col].abs();
            if val > max_val {
                max_val = val;
                pivot_row = r;
            }
        }

        if max_val <= EPS {
            continue;
        }

        if pivot_row != row {
            for j in col..aug_cols {
                aug.swap(row * aug_cols + j, pivot_row * aug_cols + j);
            }
        }

        let pivot = aug[row * aug_cols + col];
        for j in col..aug_cols {
            aug[row * aug_cols + j] /= pivot;
        }

        for r in 0..m {
            if r == row {
                continue;
            }
            let factor = aug[r * aug_cols + col];
            if factor.abs() <= EPS {
                continue;
            }
            for j in col..aug_cols {
                aug[r * aug_cols + j] -= factor * aug[row * aug_cols + j];
            }
        }

        pivot_cols.push(col);
        row += 1;
    }

    let rank_a = pivot_cols.len();
    for r in rank_a..m {
        if aug[r * aug_cols + n].abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }

    if rank_a < n {
        return NonHomogenSolution::Infinite;
    }

    let mut x = vec![0.0; n];
    for (r, &p_col) in pivot_cols.iter().enumerate() {
        let val = aug[r * aug_cols + n];
        x[p_col] = if val.abs() <= EPS { 0.0 } else { val };
    }

    NonHomogenSolution::Unique(x)
}

pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let m = a.rows;
    let n = a.cols;
    let mut rref = a.data.clone();

    let mut pivot_cols = Vec::new();
    let mut is_pivot_col = vec![false; n];
    let mut row = 0;

    for col in 0..n {
        if row >= m {
            break;
        }

        let mut pivot_row = row;
        let mut max_val = rref[row * n + col].abs();
        for r in (row + 1)..m {
            let val = rref[r * n + col].abs();
            if val > max_val {
                max_val = val;
                pivot_row = r;
            }
        }

        if max_val <= EPS {
            continue;
        }

        if pivot_row != row {
            for j in col..n {
                rref.swap(row * n + j, pivot_row * n + j);
            }
        }

        let pivot = rref[row * n + col];
        for j in col..n {
            rref[row * n + j] /= pivot;
        }

        for r in 0..m {
            if r == row {
                continue;
            }
            let factor = rref[r * n + col];
            if factor.abs() <= EPS {
                continue;
            }
            for j in col..n {
                rref[r * n + j] -= factor * rref[row * n + j];
            }
        }

        pivot_cols.push(col);
        is_pivot_col[col] = true;
        row += 1;
    }

    let free_col = match (0..n).find(|&col| !is_pivot_col[col]) {
        Some(c) => c,
        None => return HomogenSolution::TrivialOnly,
    };

    let mut vec_x = vec![0.0; n];
    vec_x[free_col] = 1.0;

    for (r, &p_col) in pivot_cols.iter().enumerate() {
        let val = -rref[r * n + free_col];
        vec_x[p_col] = if val.abs() <= EPS { 0.0 } else { val };
    }

    HomogenSolution::NonTrivial(vec_x)
}

pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let cx = a[1] * b[2] - a[2] * b[1];
    let cy = a[2] * b[0] - a[0] * b[2];
    let cz = a[0] * b[1] - a[1] * b[0];

    [
        if cx.abs() <= EPS { 0.0 } else { cx },
        if cy.abs() <= EPS { 0.0 } else { cy },
        if cz.abs() <= EPS { 0.0 } else { cz },
    ]
}

#[cfg(test)]
mod tests;
