#[derive(Debug, Clone)]
struct Cell {
    cell: u8,
}

impl Cell {
    fn new() -> Self {
        Cell { cell: 0 }
    }

    fn increment(&mut self) {
        if self.cell == 255 {
            self.cell = 0;
        } else {
            self.cell += 1;
        }
    }

    fn decrement(&mut self) {
        if self.cell == 0 {
            self.cell = 255;
        } else {
            self.cell -= 1;
        }
    }

    fn set(&mut self, c: u8) {
        self.cell = c;
    }
}

#[derive(Debug, Clone)]
struct Ptr {
    ptr: usize,
    mem_size: usize,
}

impl Ptr {
    fn new(mem_size_: usize) -> Self {
        Ptr {
            ptr: 0,
            mem_size: mem_size_,
        }
    }

    fn increment(&mut self) {
        if self.ptr == self.mem_size - 1 {
            self.ptr = 0;
        } else {
            self.ptr += 1;
        }
    }

    fn decrement(&mut self) {
        if self.ptr == 0 {
            self.ptr = self.mem_size;
        } else {
            self.ptr -= 1;
        }
    }
}

#[derive(Debug, Clone)]
struct Prog {
    prog: Vec<u8>,
    jump: Vec<usize>,
}

impl Prog {
    fn new(prog_str: String) -> Self {
        let mut prog_: Vec<u8> = Vec::new();
        for c in prog_str.chars() {
            match c {
                '>' => prog_.push(1),
                '<' => prog_.push(2),
                '+' => prog_.push(3),
                '-' => prog_.push(4),
                '.' => prog_.push(5),
                ',' => prog_.push(6),
                '[' => prog_.push(7),
                ']' => prog_.push(8),
                _ => {}
            }
        }

        let mut jump_: Vec<usize> = vec![0; prog_.len()];
        for (idx_left, taken) in prog_.iter().enumerate() {
            if *taken == 7 {
                let mut idx = idx_left;
                let idx_right: usize;
                let mut level = 0;
                loop {
                    idx += 1;
                    match prog_[idx] {
                        7 => {
                            level += 1;
                        }
                        8 => {
                            if level == 0 {
                                idx_right = idx;
                                break;
                            } else if level > 0 {
                                level -= 1;
                            } else {
                                panic!("Too many [ or ]");
                            }
                        }
                        _ => {}
                    }
                }
                jump_[idx_left] = idx_right;
                jump_[idx_right] = idx_left;
            }
        }

        Prog {
            prog: prog_,
            jump: jump_,
        }
    }
}

#[derive(Debug, Clone)]
struct Input {
    input: String,
    input_c: usize,
}

impl Input {
    fn new(input_: String) -> Self {
        Input {
            input: input_.clone(),
            input_c: 0,
        }
    }

    fn read(&mut self) -> u8 {
        let ret = match self.input.chars().nth(self.input_c) {
            None => panic!("Too many , "),
            Some(c) => c.clone() as u8,
        };
        self.input_c += 1;
        ret
    }
}

#[derive(Debug, Clone)]
struct Output {
    output: String,
}

impl Output {
    fn new() -> Self {
        Output {
            output: String::new(),
        }
    }

    fn write(&mut self, c: u8) {
        self.output.push(c as char);
    }
}

#[derive(Debug, Clone)]
struct Bf {
    prog: Prog,
    pgmem: Vec<Cell>,
    ptr: Ptr,
    input: Input,
    output: Output,
}

impl Bf {
    fn new(prog_: String, input_: String, mem_size: usize) -> Self {
        let prog__ = Prog::new(prog_);
        let mut pgmem_: Vec<Cell> = Vec::new();
        for _i in 0..mem_size {
            pgmem_.push(Cell::new());
        }
        let ptr_ = Ptr::new(mem_size);
        let input__ = Input::new(input_);
        let output_ = Output::new();

        Bf {
            prog: prog__,
            pgmem: pgmem_,
            ptr: ptr_,
            input: input__,
            output: output_,
        }
    }

    fn run(&mut self) -> String {
        let mut pg_idx: usize = 0;
        loop {
            match self.prog.prog[pg_idx] {
                1 => self.ptr.increment(),
                2 => self.ptr.decrement(),
                3 => self.pgmem[self.ptr.ptr].increment(),
                4 => self.pgmem[self.ptr.ptr].decrement(),
                5 => self.output.write(self.pgmem[self.ptr.ptr].cell),
                6 => self.pgmem[self.ptr.ptr].set(self.input.read()),
                7 => {
                    if self.pgmem[self.ptr.ptr].cell == 0 {
                        pg_idx = self.prog.jump[pg_idx];
                    }
                }
                8 => {
                    if self.pgmem[self.ptr.ptr].cell != 0 {
                        pg_idx = self.prog.jump[pg_idx];
                    }
                }
                _ => {
                    panic!("Fail preprocess!");
                }
            }
            pg_idx += 1;
            if pg_idx >= self.prog.prog.len() {
                break;
            }
        }

        self.output.output.clone()
    }
}

fn main() {
    //const
    const MEM_SIZE: usize = 16777216;

    // for arguments
    let args: Vec<String> = std::env::args().collect();
    let in_file_path = if args.len() >= 2 {
        args[1].clone()
    } else {
        String::from("source.txt")
    };

    // for source files
    let bf_code = match std::fs::read_to_string(&in_file_path) {
        Err(why) => panic!("could not read file {}: {}", &in_file_path, why),
        Ok(code) => code,
    };

    // for input
    /*
    let input = match std::io::read_to_string(std::io::stdin()) {
        Err(why) => panic!("could not read input: {}", why),
        Ok(input) => input,
    };
    */

    // run
    let mut inst = Bf::new(bf_code, /*input*/ String::new(), MEM_SIZE);
    let ret = inst.run();
    println!("{}", ret);
}
