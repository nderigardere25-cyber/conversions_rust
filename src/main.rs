use std::io;

// ==========================================
// 1. FUNCȚII UTILITARE (100% manuale)
// ==========================================

fn completeaza_stanga(s: &str, dimensiune: usize) -> String {
    let mut rezultat = String::new();
    let lipsa = if s.len() < dimensiune { dimensiune - s.len() } else { 0 };
    for _ in 0..lipsa {
        rezultat.push('0');
    }
    rezultat.push_str(s);
    rezultat
}

fn zecimal_in_binar(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut biti = Vec::new();
    while n > 0 {
        if n % 2 == 0 {
            biti.push('0');
        } else {
            biti.push('1');
        }
        n /= 2;
    }
    let mut rezultat = String::new();
    for c in biti.into_iter().rev() {
        rezultat.push(c);
    }
    rezultat
}

fn binar_in_zecimal(binar: &str) -> Result<u32, String> {
    if binar.is_empty() {
        return Err("Șir gol".to_string());
    }
    let mut val: u32 = 0;
    for c in binar.chars() {
        if c == '0' {
            val = val * 2;
        } else if c == '1' {
            val = val * 2 + 1;
        } else {
            return Err("Binar invalid (doar 0 și 1)".to_string());
        }
    }
    Ok(val)
}

fn zecimal_in_hexazecimal(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let cifre = ['0','1','2','3','4','5','6','7','8','9','A','B','C','D','E','F'];
    let mut rezultat = Vec::new();
    while n > 0 {
        rezultat.push(cifre[(n % 16) as usize]);
        n /= 16;
    }
    let mut iesire = String::new();
    for c in rezultat.into_iter().rev() {
        iesire.push(c);
    }
    iesire
}

// ==========================================
// 2. C1, C2, BCD, EXCES-3, GRAY
// ==========================================

fn complement_1(binar: &str) -> String {
    let completat = completeaza_stanga(binar, 8);
    let mut rezultat = String::new();
    for c in completat.chars() {
        if c == '0' { rezultat.push('1'); } else { rezultat.push('0'); }
    }
    rezultat
}

fn complement_2(binar: &str) -> String {
    let c1 = complement_1(binar);
    let mut biti: Vec<char> = c1.chars().collect();
    let mut transport = true;
    for i in (0..biti.len()).rev() {
        if transport {
            if biti[i] == '0' {
                biti[i] = '1';
                transport = false;
            } else {
                biti[i] = '0';
            }
        }
    }
    let mut rezultat = String::new();
    for c in biti {
        rezultat.push(c);
    }
    rezultat
}

fn zecimal_in_bcd(n: u32) -> String {
    let mut cifre = Vec::new();
    let mut temp = n;
    if temp == 0 {
        cifre.push(0);
    } else {
        while temp > 0 {
            cifre.push(temp % 10);
            temp /= 10;
        }
        cifre.reverse();
    }

    let mut rezultat = String::new();
    for (i, d) in cifre.iter().enumerate() {
        let b = zecimal_in_binar(*d);
        let b4 = completeaza_stanga(&b, 4);
        rezultat.push_str(&b4);
        if i < cifre.len() - 1 {
            rezultat.push(' ');
        }
    }
    rezultat
}

fn zecimal_in_exces3(n: u32) -> String {
    let mut cifre = Vec::new();
    let mut temp = n;
    if temp == 0 {
        cifre.push(0);
    } else {
        while temp > 0 {
            cifre.push(temp % 10);
            temp /= 10;
        }
        cifre.reverse();
    }

    let mut rezultat = String::new();
    for (i, d) in cifre.iter().enumerate() {
        let b = zecimal_in_binar(*d + 3);
        let b4 = completeaza_stanga(&b, 4);
        rezultat.push_str(&b4);
        if i < cifre.len() - 1 {
            rezultat.push(' ');
        }
    }
    rezultat
}

fn binar_in_gray(binar: &str) -> Result<String, String> {
    let mut caractere = binar.chars();
    let primul = match caractere.next() {
        Some(c) => c,
        None => return Err("Șir gol".to_string()),
    };
    if primul != '0' && primul != '1' {
        return Err("Binar invalid".to_string());
    }
    let mut rezultat = String::new();
    rezultat.push(primul);
    let mut anterior = primul;
    for c in caractere {
        if c != '0' && c != '1' {
            return Err("Binar invalid".to_string());
        }
        if c != anterior {
            rezultat.push('1');
        } else {
            rezultat.push('0');
        }
        anterior = c;
    }
    Ok(rezultat)
}

// ==========================================
// 3. MENIU CLI
// ==========================================

fn main() {
    loop {
        println!("\n=== CONVERSII NUMERICE ===");
        println!("1. Zecimal -> Binar");
        println!("2. Binar -> Zecimal");
        println!("3. Zecimal -> Hexazecimal");
        println!("4. Complement față de 1 (binar)");
        println!("5. Complement față de 2 (binar)");
        println!("6. Zecimal -> BCD");
        println!("7. Zecimal -> Exces-3");
        println!("8. Binar -> Gray");
        println!("0. Ieșire");
        print!("Alegerea dvs.: ");

        let mut alegere = String::new();
        io::stdin().read_line(&mut alegere).unwrap();
        let alegere = alegere.trim();

        if alegere == "0" {
            println!("La revedere!");
            break;
        }

        match alegere {
            "1" => {
                let n = citeste_intreg("Introduceți un număr zecimal: ");
                println!("Rezultat: {}", zecimal_in_binar(n));
            }
            "2" => {
                let b = citeste_sir("Introduceți un număr binar: ");
                match binar_in_zecimal(&b) {
                    Ok(n) => println!("Rezultat: {}", n),
                    Err(e) => println!("Eroare: {}", e),
                }
            }
            "3" => {
                let n = citeste_intreg("Introduceți un număr zecimal: ");
                println!("Rezultat: {}", zecimal_in_hexazecimal(n));
            }
            "4" => {
                let b = citeste_sir("Introduceți un binar (max 8 biți): ");
                println!("C1: {}", complement_1(&b));
            }
            "5" => {
                let b = citeste_sir("Introduceți un binar (max 8 biți): ");
                println!("C2: {}", complement_2(&b));
            }
            "6" => {
                let n = citeste_intreg("Introduceți un număr zecimal: ");
                println!("BCD: {}", zecimal_in_bcd(n));
            }
            "7" => {
                let n = citeste_intreg("Introduceți un număr zecimal: ");
                println!("Exces-3: {}", zecimal_in_exces3(n));
            }
            "8" => {
                let b = citeste_sir("Introduceți un număr binar: ");
                match binar_in_gray(&b) {
                    Ok(g) => println!("Gray: {}", g),
                    Err(e) => println!("Eroare: {}", e),
                }
            }
            _ => println!("Alegere invalidă."),
        }
    }
}

fn citeste_intreg(mesaj: &str) -> u32 {
    loop {
        print!("{}", mesaj);
        let mut s = String::new();
        io::stdin().read_line(&mut s).unwrap();
        let curatat = s.trim();
        let mut val: u32 = 0;
        let mut ok = !curatat.is_empty();
        for c in curatat.chars() {
            if c >= '0' && c <= '9' {
                val = val * 10 + (c as u32 - '0' as u32);
            } else {
                ok = false;
                break;
            }
        }
        if ok {
            return val;
        }
        println!("Vă rugăm introduceți un număr întreg pozitiv valid.");
    }
}

fn citeste_sir(mesaj: &str) -> String {
    print!("{}", mesaj);
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}