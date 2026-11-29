use proconio::input;

fn main() {
    input! {n: usize, m: usize, mut field_to_player: [usize; n], xy: [(usize, usize); m]}
    let mut player_to_field: Vec<usize> = vec![0; 101];
    for i in 0..n {
        player_to_field[field_to_player[i]] = i;
    }
    for &(from_player, to_player) in xy.iter() {
        let from_field: usize = player_to_field[from_player];
        // let to_field: usize = player_to_field[to_player];
        player_to_field[from_field] = 0;
        field_to_player[from_field] = to_player;
        player_to_field[to_player] = from_field;
    }
    field_to_player.sort();
    for field in 0..n {
        print!("{} ", field_to_player[field]);
    }
    println!("");
}
