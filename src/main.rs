use std::{env, process};
use std::net::IpAddr;
use std::str::FromStr;

use clap::builder::Str;
struct Arguments{
    flag:String,
    ipaddr:IpAddr,
    threads:u8,
}

impl Arguments {
    fn new(args:&[String])->Result<Arguments,&'static str>{
        if args.len() < 2{
            return Err("too low arguments")
        }else if args.len() > 4{
            return Err("too many arguments")
        }
        let f = args[1].clone();
        if let Ok(ipaddr) = IpAddr::from_str(&f){
            return Ok(Arguments { flag:String::from(""), ipaddr, threads:4 })
        }else {
            let flag = args[1].clone();
            if flag.contains("-h")||flag.contains("-help")&&args.len()==2{
                println!("usage of -j to select how many threads you want");
                return Err("-help")
            }else if flag.contains("-h")|| flag.contains("-help") {
                return Err("too many arguments");
            }else if flag.contains("-j"){
                let ipaddr = match IpAddr::from_str(&args[3]) {
                    Ok(s) =>s,
                    Err(_) => return Err("not a valid ip address must be ipv4 or ipv6")
                };
                let threads = match args[2].parse::<u8>(){
                    Ok(s) =>s,
                    Err(_)=> return Err("unable to parst the thread number")
                };
                return Ok(Arguments { flag, ipaddr, threads });
            }else {
                return Err("invalid syntax");
            }
        }
    }
}

fn main(){
    let args:Vec<String> = env::args().collect();
    let program = args[0].clone();
    let arguments = Arguments::new(&args).unwrap_or_else(
        |err|{
            if err.contains("-help"){
                process::exit(0);
            }else {
                eprintln!("error in parsing arguments ");
                process::exit(0);
            }
        }
    );

}