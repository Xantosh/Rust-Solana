fn main() {
    //unsigned integer
    //u8 ,u16, u32, u64, u128

    let unsigned: u8 = 16;

    // signed integer
    //i8 , i16, i32, i64
    let signed: i8 = -20;

    //float is used for decimals
    let float: f32 = 3.101;

    println!("unsigned : {}\n signed: {}\n float:{}",unsigned, signed, float);

    //char - can only be

    let letter = "c132";

    let emoji = "\u{1F600}";

    println!("letter : {} , emoji: {}", letter, emoji);

    let is_true: bool = true;

    println!("bool : {}", is_true);

    //compund types are arrays and tuples

    //arrays

    let arr: [u8; 3] = [1, 2, 3];
    let other_arr : [i8; 5] = [-100; 5];

    println!("index: {}, lenght: {}", arr[0], arr.len());

    println!("{:?}", other_arr);


    //tuples
    let tup1: (u8, bool, f32) = (5, true, 2.1);

    let tup2 = (1, 2);

    println!("first: {}, second: {}, third: {}", tup1.0, tup1.1, tup1.2);

    println!("{:?}", tup2);


}
