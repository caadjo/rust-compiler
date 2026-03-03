fn func(v: &[Ponto], n: i32, t: &Triangulo) -> f64 {
    if n <= 0 {
        return 1.0;
    } else if n == 1 {
        return 1.01 + v[0].x as f64 / 1.0e2 + v[0].y as f64 / 0.1e-2 - (t.a.x * t.a.x) as f64 + (t.b.y * t.c.x) as f64;
    }
    let mut res: f64 = 0.25e-13;
    let mut i: i32 = n - 1;
    while i >= 0 && v[i as usize].x > 0 {
        let temp: f64 = (v[i as usize].y * v[i as usize].x % 123) as f64;
        if temp < 0.0 {
            res -= res * 2.0e-2 + func(v, n - 1, t) * temp - (t.a.y * t.cor) as f64;
        } else {
            res += res * 0.3e3 + func(v, n - 2, t) * temp + (t.c.x * t.cor) as f64;
            println!("Estranho, ne?");
        }
        i -= 1;
    }
    return res;
}

fn f2(t: &Triangulo) -> i32 {
    let mut a: i32 = 0;
    let mut soma: [f64; 10] = [0.0; 10];
    if (t.a.x >= 10 || t.b.y > 20 || t.a.y < 30 || t.b.x <= 50) && !(t.c.x != 90 || t.c.y == 0) {
        return 10 % 3;
    } else {
        a = 1;
    }
    while a < 10 {
        let mut total: i32 = 0;
        total += t.c.x * t.c.y;
        total += t.b.x * t.a.y;
        total += t.a.x * t.b.y;
        soma[a as usize] = (total % 100) as f64;
        a = a + 1;
    }
    return a;
}

struct Ponto {
    x: i32,
    y: i32,
}

struct Triangulo {
    a: Ponto,
    b: Ponto,
    c: Ponto,
    cor: i32,
}