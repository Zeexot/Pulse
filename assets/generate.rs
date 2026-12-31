// Run from the repository root. Coordinates use the same 40-unit grid as the Pulse header.
fn pixel(x: f32, y: f32) -> Option<[u32; 3]> {
    let dx = (x - 20.).abs() - 8.;
    let dy = (y - 20.).abs() - 8.;
    if dx.max(0.).powi(2) + dy.max(0.).powi(2) > 144. {
        return None;
    }
    let line = [
        (5., 21.),
        (12., 21.),
        (17., 10.),
        (23., 30.),
        (28., 19.),
        (35., 19.),
    ];
    let dark = line.windows(2).any(|p| {
        let (a, b) = p[0];
        let (c, d) = p[1];
        let (u, v) = (c - a, d - b);
        let t = (((x - a) * u + (y - b) * v) / (u * u + v * v)).clamp(0., 1.);
        (x - a - t * u).powi(2) + (y - b - t * v).powi(2) <= 1.55 * 1.55
    });
    Some(if dark { [24, 16, 12] } else { [198, 228, 83] })
}
fn main() {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut dir = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = Vec::new();
    for n in sizes {
        let stride = n.div_ceil(32) * 4;
        let len = 40 + n * (4 * n + stride);
        dir.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        dir.extend(len.to_le_bytes());
        dir.extend((6 + 16 * sizes.len() as u32 + data.len() as u32).to_le_bytes());
        for t in [40, n, 2 * n, 0x00200001, 0, 4 * n * n, 0, 0, 0, 0] {
            data.extend(t.to_le_bytes());
        }
        let mut mask = vec![0u8; (stride * n) as usize];
        for y in 0..n {
            for x in 0..n {
                let mut sum = [0u32; 3];
                let mut k = 0;
                for v in 0..4 {
                    for u in 0..4 {
                        let axis = |a: u32| (a as f32 + 0.5) * 10. / n as f32;
                        if let Some(bgr) = pixel(axis(4 * x + u), axis(4 * (n - 1 - y) + v)) {
                            for i in 0..3 {
                                sum[i] += bgr[i];
                            }
                            k += 1;
                        }
                    }
                }
                if k == 0 {
                    mask[(y * stride + x / 8) as usize] |= 128 >> (x % 8);
                }
                data.extend(sum.map(|a| (a / k.max(1)) as u8));
                data.push(((255 * k + 8) / 16) as u8);
            }
        }
        data.extend(mask);
    }
    dir.extend(data);
    std::fs::write("assets/Pulse.ico", dir).unwrap();
}
