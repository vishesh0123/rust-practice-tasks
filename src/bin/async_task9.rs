use trpl::StreamExt;

fn main() {
    trpl::run(async {
        let s = trpl::stream_from_iter(1..=100);

        let mut transform = s
            .filter(|num| (num % 5 == 0) || (num % 3 == 0))
            .map(|num| num * num)
            .take(10);

        let mut sum = 0;
        while let Some(res) = transform.next().await {
            println!("{}", res);
            sum += res;
        }

        println!("Sum : {}", sum);
    })
}
