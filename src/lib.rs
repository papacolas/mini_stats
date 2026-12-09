pub fn moyenne(valeurs: &[f64]) -> Option<f64> {
    if valeurs.is_empty() {
        return None;
    }
    let somme: f64 = valeurs.iter().sum();
    Some(somme / valeurs.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moyenne_de_trois_valeurs() {
        assert_eq!(moyenne(&[1.0, 2.0, 3.0]), Some(2.0));
    }

    #[test]
    fn moyenne_d_une_seule_valeur() {
        assert_eq!(moyenne(&[42.0]), Some(42.0));
    }

    #[test]
    fn moyenne_d_une_liste_vide() {
        assert_eq!(moyenne(&[]), None);
    }

    #[test]
    fn moyenne_valeurs_negatives() {
        assert_eq!(moyenne(&[-1.0, -2.0, -3.0]), Some(-2.0));
    }
}