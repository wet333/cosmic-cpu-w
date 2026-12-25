//! Separa lo que quedaría encimado: los valores de un gráfico, los globos de una escala.

/// Los lugares pedidos, con `gap` entre cada uno y el siguiente como mínimo, lo más cerca posible de donde
/// tenían que ir y sin salirse de `room`. Conserva el orden de la lista.
pub fn spread(wanted: &[f32], gap: f32, room: f32) -> Vec<f32> {
    // Si no entran todos, más juntos.
    let gap = gap.min(room / wanted.len() as f32);
    let mut order: Vec<usize> = (0..wanted.len()).collect();
    order.sort_by(|a, b| wanted[*a].total_cmp(&wanted[*b]));
    let mut placed = wanted.to_vec();
    // Primero hacia adelante, y después hacia atrás los que se salieron.
    let mut first_free = gap / 2.0;
    for i in &order {
        placed[*i] = placed[*i].max(first_free);
        first_free = placed[*i] + gap;
    }
    let mut last_free = room - gap / 2.0;
    for i in order.iter().rev() {
        placed[*i] = placed[*i].min(last_free);
        last_free = placed[*i] - gap;
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_would_overlap_is_separated() {
        assert_eq!(spread(&[50.0, 52.0], 14.0, 100.0), [50.0, 64.0]);
        assert_eq!(spread(&[20.0, 60.0], 14.0, 100.0), [20.0, 60.0]);
        // Pegados al final, van hacia atrás.
        assert_eq!(spread(&[98.0, 99.0], 14.0, 100.0), [79.0, 93.0]);
    }

    #[test]
    fn if_they_do_not_fit_they_are_closer_and_none_is_lost() {
        assert_eq!(
            spread(&[5.0, 5.0, 5.0, 5.0], 14.0, 40.0),
            [5.0, 15.0, 25.0, 35.0]
        );
    }
}
