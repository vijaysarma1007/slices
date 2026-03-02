fn main() {
    let action_hero = String::from("Arnold Schwarzenegger");
    let first_name = &action_hero[0..6];
    let last_name = &action_hero[7..21];
    let alt_last_name = &action_hero[7..];
    println!("{first_name}");
    println!("{last_name}");

    let action_hero2 = "Arnold Schwarzenegger";
    let first_name2 = &action_hero2[0..6];
    let alt_frist_name2 = &action_hero[..6];
    println!("{first_name2}");

    let full_name = &action_hero[..];
    println!("full name: {}", full_name);

    let food = "pizza";
    println!("food byte length: {}", food.len()); // output -> 5 (length in bytes)

    let characters = "☺️😂😊😢🚫";
    println!("characters byte length: {}", characters.len()); //output -> 22

    let pizza_slice = &food[0..3];
    println!("pizaa slice byte length: {}", pizza_slice.len()); //output -> 3

    let action_hero = String::from("Iron Man");
    do_hero_stuff(&action_hero);
    let another_action_hero = "Spider Man";
    do_hero_stuff(another_action_hero);

    //array slice
    let values = [4, 8, 15, 16, 23, 42];
    let my_slice = &values[0..3];
    println!("{my_slice:?}");

    let my_slice = &values[2..4];
    println!("{my_slice:?}");

    let regular_reference = &values;
    print_length(regular_reference);
    let slice_of_three = &values[..3];
    print_length(slice_of_three);

    let mut my_array = [10, 15, 20, 25, 30];
    let my_slice = &mut my_array[2..4];
    println!("my slice: {:?}", my_slice);

    my_slice[0] = 100;
    println!("modifued slice {:?}", my_slice);
    println!("my array after modification {:?}", my_array);


    let name = String::from("vijay");
    let a = &name;
    let b = &name[..];
}

fn print_length(reference: &[i32]) {
    println!("{}", reference.len());
}

fn do_hero_stuff(hero_name: &str) {
    println!("{hero_name} saves the day");
}
