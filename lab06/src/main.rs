trait Command {
    fn get_name(&self) -> &str;
    fn exec(&mut self, args: &[String]);

}

struct PingStruct;

impl Command for PingStruct {
    fn get_name(&self) -> &str {
        "ping"
    }
    fn exec (&mut self, _args: &[String]){
        println!( "ping");
    }
}

struct CountStruct;

impl Command for CountStruct {
    fn get_name(&self) -> &str {
        "ping"
    }

    fn exec (&mut self, args: String ){
        println!( " sunt {} argumente", args.len());
    }
}

struct TimesCommand {
    pub count: usize,
}

impl Command for TimesCommand {
    fn get_name(&self) -> &str {
        "times"
    }

    fn exec(&mut self, _args: &[String]) {
        self.count += 1;
        println!("times called {} time(s)", self.count);
    }
}

struct UpperCommand;

impl Command for UpperCommand {
    fn get_name(&self) -> &str {
        "ping"
    }

    fn exec(&mut self, _args: &[String]){
        
    }
}

fn main() {
    println!("Hello, world!");
}
