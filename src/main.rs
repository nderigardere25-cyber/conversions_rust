use std::io;

// ==========================================
// 1. FONCTIONS UTILITAIRES (100% manuelles)
// ==========================================

/// Ajoute des zéros à gauche pour atteindre `taille` caractères
fn completer_gauche(s: &str, taille: usize) -> String {
    let mut res = String::new();
    let manquants = if s.len() < taille { taille - s.len() } else { 0 };
    for _ in 0..manquants {
        res.push('0');
    }
    res.push_str(s);
    res
}

/// Convertit un nombre décimal positif en binaire
fn decimal_vers_binaire(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut bits = Vec::new();
    while n > 0 {
        if n % 2 == 0 {
            bits.push('0');
        } else {
            bits.push('1');
        }
        n /= 2;
    }
    let mut res = String::new();
    for c in bits.into_iter().rev() {
        res.push(c);
    }
    res
}

/// Convertit une chaîne binaire en décimal
fn binaire_vers_decimal(bin: &str) -> Result<u32, String> {
    if bin.is_empty() {
        return Err("Chaîne vide".to_string());
    }
    let mut val: u32 = 0;
    for c in bin.chars() {
        if c == '0' {
            val = val * 2;
        } else if c == '1' {
            val = val * 2 + 1;
        } else {
            return Err("Binaire invalide (0 et 1 uniquement)".to_string());
        }
    }
    Ok(val)
}

/// Convertit un décimal en hexadécimal
fn decimal_vers_hexa(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let chiffres = ['0','1','2','3','4','5','6','7','8','9','A','B','C','D','E','F'];
    let mut res = Vec::new();
    while n > 0 {
        res.push(chiffres[(n % 16) as usize]);
        n /= 16;
    }
    let mut sortie = String::new();
    for c in res.into_iter().rev() {
        sortie.push(c);
    }
    sortie
}

// ==========================================
// 2. C1, C2, BCD, EXCESS-3, GRAY
// ==========================================

/// Complément à 1 sur 8 bits
fn complement_a_1(bin: &str) -> String {
    let padded = completer_gauche(bin, 8);
    let mut res = String::new();
    for c in padded.chars() {
        if c == '0' { res.push('1'); } else { res.push('0'); }
    }
    res
}

/// Complément à 2 sur 8 bits (C1 + 1)
fn complement_a_2(bin: &str) -> String {
    let c1 = complement_a_1(bin);
    let mut bits: Vec<char> = c1.chars().collect();
    let mut retenue = true;
    for i in (0..bits.len()).rev() {
        if retenue {
            if bits[i] == '0' {
                bits[i] = '1';
                retenue = false;
            } else {
                bits[i] = '0';
            }
        }
    }
    let mut res = String::new();
    for c in bits {
        res.push(c);
    }
    res
}

/// BCD : chaque chiffre décimal codé sur 4 bits
fn decimal_vers_bcd(n: u32) -> String {
    // On convertit d'abord n en chaîne de chiffres décimaux sans format!
    let mut chiffres = Vec::new();
    let mut temp = n;
    if temp == 0 {
        chiffres.push(0);
    } else {
        while temp > 0 {
            chiffres.push(temp % 10);
            temp /= 10;
        }
        chiffres.reverse();
    }

    let mut res = String::new();
    for (i, d) in chiffres.iter().enumerate() {
        let b = decimal_vers_binaire(*d);
        let b4 = completer_gauche(&b, 4);
        res.push_str(&b4);
        if i < chiffres.len() - 1 {
            res.push(' ');
        }
    }
    res
}

/// Excès-3 : BCD + 3 sur chaque chiffre
fn decimal_vers_excess3(n: u32) -> String {
    let mut chiffres = Vec::new();
    let mut temp = n;
    if temp == 0 {
        chiffres.push(0);
    } else {
        while temp > 0 {
            chiffres.push(temp % 10);
            temp /= 10;
        }
        chiffres.reverse();
    }

    let mut res = String::new();
    for (i, d) in chiffres.iter().enumerate() {
        let b = decimal_vers_binaire(*d + 3);
        let b4 = completer_gauche(&b, 4);
        res.push_str(&b4);
        if i < chiffres.len() - 1 {
            res.push(' ');
        }
    }
    res
}

/// Code Gray : binaire -> Gray
fn binaire_vers_gray(bin: &str) -> Result<String, String> {
    let mut chars = bin.chars();
    let first = match chars.next() {
        Some(c) => c,
        None => return Err("Chaîne vide".to_string()),
    };
    if first != '0' && first != '1' {
        return Err("Binaire invalide".to_string());
    }
    let mut res = String::new();
    res.push(first);
    let mut prev = first;
    for c in chars {
        if c != '0' && c != '1' {
            return Err("Binaire invalide".to_string());
        }
        if c != prev {
            res.push('1');
        } else {
            res.push('0');
        }
        prev = c;
    }
    Ok(res)
}

// ==========================================
// 3. MENU CLI
// ==========================================

fn main() {
    loop {
        println!("\n=== CONVERSIONS NUMÉRIQUES ===");
        println!("1. Décimal -> Binaire");
        println!("2. Binaire -> Décimal");
        println!("3. Décimal -> Hexadécimal");
        println!("4. Complément à 1 (binaire)");
        println!("5. Complément à 2 (binaire)");
        println!("6. Décimal -> BCD");
        println!("7. Décimal -> Excès-3");
        println!("8. Binaire -> Gray");
        println!("0. Quitter");
        print!("Votre choix : ");

        let mut choix = String::new();
        io::stdin().read_line(&mut choix).unwrap();
        let choix = choix.trim();

        if choix == "0" {
            println!("Au revoir !");
            break;
        }

        match choix {
            "1" => {
                let n = lire_entier("Entrez un nombre décimal : ");
                println!("Résultat : {}", decimal_vers_binaire(n));
            }
            "2" => {
                let b = lire_chaine("Entrez un binaire : ");
                match binaire_vers_decimal(&b) {
                    Ok(n) => println!("Résultat : {}", n),
                    Err(e) => println!("Erreur : {}", e),
                }
            }
            "3" => {
                let n = lire_entier("Entrez un nombre décimal : ");
                println!("Résultat : {}", decimal_vers_hexa(n));
            }
            "4" => {
                let b = lire_chaine("Entrez un binaire (8 bits max) : ");
                println!("C1 : {}", complement_a_1(&b));
            }
            "5" => {
                let b = lire_chaine("Entrez un binaire (8 bits max) : ");
                println!("C2 : {}", complement_a_2(&b));
            }
            "6" => {
                let n = lire_entier("Entrez un nombre décimal : ");
                println!("BCD : {}", decimal_vers_bcd(n));
            }
            "7" => {
                let n = lire_entier("Entrez un nombre décimal : ");
                println!("Excès-3 : {}", decimal_vers_excess3(n));
            }
            "8" => {
                let b = lire_chaine("Entrez un binaire : ");
                match binaire_vers_gray(&b) {
                    Ok(g) => println!("Gray : {}", g),
                    Err(e) => println!("Erreur : {}", e),
                }
            }
            _ => println!("Choix invalide."),
        }
    }
}

fn lire_entier(prompt: &str) -> u32 {
    loop {
        print!("{}", prompt);
        let mut s = String::new();
        io::stdin().read_line(&mut s).unwrap();
        let trimmed = s.trim();
        // On parse manuellement pour éviter toute conversion toute faite
        let mut val: u32 = 0;
        let mut ok = !trimmed.is_empty();
        for c in trimmed.chars() {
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
        println!("Veuillez entrer un entier positif valide.");
    }
}

fn lire_chaine(prompt: &str) -> String {
    print!("{}", prompt);
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}