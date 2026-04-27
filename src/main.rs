#![allow(dead_code, unused_imports)]

use std::fmt;
use std::fs::{File, read_to_string};
use std::io::{self, Read};
use std::process::exit;

fn main() {
    // Error handling is the process of dealing with
    // potential errors from operations that can go wrong
    // recoverable errors are errors that we can define code to handle
    // unrecoverable errors are errors that cause the program to be unable to proceed
    // backtrace is the list of file and function that we running at the point that the error occurred

    // we can make error with panic macro
    // when program panic the rust will clear all stack and heap dat to avoid corruption and this called unwinding
    // panic!("Kooooooni");

    // the exist function exist the program
    // the graceful exist without error we can pass the 0
    // if we have error we can pass 1 or grater than 1
    // exit(1);

    // eprintln! macro e stands for error
    // it is standard error
    // the standard output and standard error output it's like two channel to output
    // the difference is that in writing in a file the standard output will write on the file but the error standard output will not
    // if you run cargo run > example.txt the standard output will write but error output will not
    // the standard and error are like two channel success channel and error channel
    println!("Something Bitch");
    eprintln!("Ridi");

    // opening a file
    // if the error is recoverable mostly we return Result enum
    let file = match File::open("story.txt") {
        Ok(file) => file,
        Err(msg) => {
            eprintln!("{msg}");
            exit(1);
        }
    };

    println!("{file:?}");

    // asking input from user
    let mut file_path = String::new();
    println!("Please enter a file path");

    // match stdin().read_line(&mut file_path) {
    //     Ok(size) => {
    //         println!("The size of teh user input is: {size}")
    //     }
    //     Err(error) => {
    //         eprintln!("{error}");
    //         exit(1);
    //     }
    // }

    // because we need only if we have error exist the program instead of using match
    if let Err(error) = io::stdin().read_line(&mut file_path) {
        eprintln!("{error}");
        exit(1);
    }

    // because the enter that user press is captured in string we need to trim it
    let mut file = match File::open(file_path.trim()) {
        Ok(file) => file,
        Err(msg) => {
            eprintln!("{msg}");
            exit(1);
        }
    };
    println!("{file:?}");

    // reeding file content
    let mut content = String::new();
    let read_operation = file.read_to_string(&mut content);

    if let Err(error) = read_operation {
        eprintln!("{error}");
        exit(1);
    }

    println!("{content}");

    // propagating the error
    // means bubble up the error
    // so the caller can do what ever they want
    let content_result = read_file();

    match content_result {
        Ok(content) => {
            println!("{content}");
        }
        Err(err) => {
            eprintln!("{err}");
            exit(1);
        }
    }

    // Understanding Error type Redecoration
    // There are many Error type in std
    // like  fmt::Error and io::Error
    // redeclare teh io::Result
    // pub type Result<T> = result::Result<T, Error>;

    // the try operator
    // we can put ? operator after result enum
    // if the result is ok it return the content and if it is error it return error

    // the read_to_string associated function on fs
    let content = read_to_string("story.txt");
    println!("{:?}", content);

    // using with operator
    // we can use the ? operator on Option enum too just like ? on the result
    // that mean if the type is None return early
    let mut animals = vec!["Giraffe", " Monkey", "zebra"];
    let length: Option<usize> = length_of_last_element(&mut animals);
    println!("{:?}", length);
    let length: Option<usize> = length_of_last_element(&mut animals);
    println!("{:?}", length);
    let length: Option<usize> = length_of_last_element(&mut animals);
    println!("{:?}", length);
}

fn read_file() -> Result<String, io::Error> {
    println!("Please enter a file path");
    let mut file_path = String::new();

    // this actually is exactly like what teh code is below
    io::stdin().read_line(&mut file_path)?;

    // if let Err(error) = io::stdin().read_line(&mut file_path) {
    // we should return it
    // we can only at end of the file we can omit the return and semicolon
    // this propagating the Error
    // return Err(error);
    // }

    // this actually is exactly like what teh code is below
    // let mut file = File::open(file_path.trim())?;

    // let mut file = match File::open(file_path.trim()) {
    //     Ok(file) => file,
    //     Err(error) => return Err(error),
    // };

    let mut content = String::new();
    File::open(file_path.trim())?.read_to_string(&mut content)?;
    // file.read_to_string(&mut content)?;
    // let read_operation = file.read_to_string(&mut content);

    // if let Err(error) = read_operation {
    //     return Err(error);
    // }

    Ok(content)
}

fn length_of_last_element(input: &mut Vec<&str>) -> Option<usize> {
    let last_element = input.pop()?;
    Some(last_element.len())
}
