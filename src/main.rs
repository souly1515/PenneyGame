use std::sync::{Arc, Mutex};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let iterations = args.get(1).map(String::as_str).unwrap_or("100000").parse::<u32>().unwrap_or(100000);
    let p1_str = args.get(2).map(String::as_str).unwrap_or("THH");
    let results = Arc::new([const { Mutex::new(0) }; 8]);
    let p1 :[bool; 3] = [
        (p1_str.chars().nth(0).unwrap_or('T') == 'H'), 
        (p1_str.chars().nth(1).unwrap_or('H') == 'H'),
        (p1_str.chars().nth(2).unwrap_or('H') == 'H')];

    println!("P1 chose {}, iterations: {}\n", p1_str, iterations);
    
    let start = std::time::Instant::now();
    
    const SPLITS : usize = 512;
    let mut handles = Vec::new();
    for _i in 0..SPLITS
    {
        handles.push(std::thread::spawn(
            { 
                let p1_copy = p1;
                let iterations_copy = iterations; 
                let results_copy = Arc::clone(&results);
                move || { penney_game(results_copy, p1_copy, iterations_copy / SPLITS as u32); }
            }));
    }

    for handle in handles
    {
        handle.join().unwrap();
    }

    let end = std::time::Instant::now();
    let dur = end-start;
    println!("penney_game took {}.{} s", dur.as_secs(), dur.subsec_nanos());

    println!("results:");
    for i in 0..8
    {
        if convert_to_index(p1, 0) == i as usize
        {
            println!("{}: Chosen", p1_str);
        }
        else
        {
            let val = results[i].lock().unwrap();
            println!("{}: {}, {}%", convert_to_text(index_to_sequence(i), 0), *val, *val as f32 / iterations as f32 * 100.0f32);
        }
    }
}

/*
0: TTT
1: TTH
2: THT
3: THH
4: HTT
5: HTH
6: HHT
7: HHH
*/

fn convert_to_text(sequence : [bool; 3], start: usize) -> String
{
    let mut ret : String = String::from("");
    for i in 0..3
    {
        if sequence[(i + start) % 3]
        {
            ret.push('H')
        }
        else
        {
            ret.push('T')
        }
    }
    return ret;
}
fn index_to_sequence(index : usize) -> [bool; 3]
{
    let mut sequence : [bool; 3] = [false; 3];
    let mut temp = 1;
    for i in 0..3
    {
        sequence[i] = (index & temp) != 0;
        temp <<= 1;
    }
    return sequence;
}


fn convert_to_index(sequence : [bool; 3], start : usize) -> usize
{
    let mut ret : usize = 0 ;
    for i in 0..3
    {
        ret += (sequence[(i + start) % 3] as usize) << i;
    }
    return ret;
}

fn penney_game (results : Arc<[Mutex<u32>; 8]>, p1 : [bool; 3], iterations : u32)
{
    let mut local_results : [u32; 8] = [0; 8]; 
    for _i in 0..iterations 
    {
        let mut go = true;
        let mut last3 : [bool; 3] = [rand::random(), rand::random(), rand::random()];

        let mut start = 0;
        let mut iter_result = [false; 8];
        while go
        {
            for j in 0..3
            {
                if p1[j] != last3[(j + start) % 3]
                {
                    break;
                }
                if j == 2
                {
                    go = false;
                }
            }
            let index = convert_to_index(last3, start);
            if !iter_result[index]
            {
                local_results[index] += 1;
                iter_result[index] = true;
            }

            last3[start] = rand::random();
            start = (start + 1) % 3;
        }
    }

    for index in 0..8
    {
        let mut val = results[index].lock().unwrap();
        *val += local_results[index];
    }
}