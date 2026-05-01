// 入力された数値に基づいてフィボナッチ数列のn番目の値を計算するプログラム
use std::io;

fn main() {
    println!("フィボナッチ数列の何番目を求めますか？");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("入力の読み込みに失敗しました");

    let input: u32 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("有効な数値を入力してください");
            return;
        }
    };

    let result = fib(input);
    println!("フィボナッチ数列の{input}番目の値は{result}です");
}

// フィボナッチ数列のn番目を生成する関数
fn fib(n: u32) -> u32 {
    if n == 0 {
        0
    } else if n == 1 {
        1
    } else {
        fib(n - 1) + fib(n - 2)
    }
}
