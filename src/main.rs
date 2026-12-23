use core::panic;

struct CPU {
    current_operation: u16,
    registers: [u8; 16],
    memory: [u16; 256],
    program_counter: usize,
    call_stack: Vec<usize>,
}

impl CPU {
    fn execute(&mut self) -> bool {
        let opcode = (self.current_operation & 0xF000) >> 12;

        match opcode {
            0 => {
                //ADD
                let first_reg = ((self.current_operation & 0x0F00) >> 8) as usize;
                let second_reg = ((self.current_operation & 0x00F0) >> 4) as usize;
                let dest_reg = (self.current_operation & 0x000F) as usize;

                self.registers[dest_reg] =
                    self.registers[first_reg].wrapping_add(self.registers[second_reg]);

                true
            }

            1 => {
                // MUL
                let first_reg = ((self.current_operation & 0x0F00) >> 8) as usize;
                let second_reg = ((self.current_operation & 0x00F0) >> 4) as usize;
                let dest_reg = (self.current_operation & 0x000F) as usize;

                self.registers[dest_reg] =
                    self.registers[first_reg].wrapping_mul(self.registers[second_reg]);

                true
            }
            2 => {
                //JMP
                self.program_counter = (self.current_operation & 0x0FFF) as usize;
                true
            }
            3 => {
                //CALL
                self.call_stack.push(self.program_counter);
                self.program_counter = (self.current_operation & 0x0FFF) as usize;
                true
            }
            4 => {
                match self.call_stack.pop() {
                    Some(v) => {
                        self.program_counter = v;
                    }
                    None => {
                        println!("Error: RET with empty call stack");
                        return false;
                    }
                }
                true
            }
            0xF => {
                //println!("HALT");
                return false;
            }
            _ => {
                println!("Unknown instruction");
                false
            }
        }
    }

    fn fetch(&mut self) {
        self.current_operation = self.memory[self.program_counter];
        self.program_counter += 1;
    }
}
fn main() {
    let mut cpu = CPU {
        current_operation: 0,
        registers: [0; 16],
        memory: [0; 256],
        program_counter: 0,
        call_stack: Vec::new(),
    };

    // Main program
    cpu.memory[0] = 0x4000;

    cpu.registers[0] = 10;
    cpu.registers[1] = 20;
    //cpu.execute();
    loop {
        cpu.fetch();
        if !cpu.execute() {
            break;
        }
    }

    println!("R2 {}", cpu.registers[2]);
    println!("R3 {}", cpu.registers[3]);
    println!("R4 {}", cpu.registers[4]);
    //println!("R5 {}", cpu.registers[5]);

    println!("{}", cpu.call_stack.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let mut cpu = CPU {
            current_operation: 0x0012,
            registers: [0; 16],
            memory: [0; 256],
            program_counter: 0,
            call_stack: Vec::new(),
        };

        cpu.registers[0] = 10;
        cpu.registers[1] = 20;

        cpu.execute();

        assert_eq!(cpu.registers[2], 30);
    }

    #[test]
    fn test_add_overflow() {
        let mut cpu = CPU {
            current_operation: 0x0012,
            registers: [0; 16],
            memory: [0; 256],
            program_counter: 0,
            call_stack: Vec::new(),
        };

        cpu.registers[0] = 200;
        cpu.registers[1] = 100;

        cpu.execute();

        assert_eq!(cpu.registers[2], 44);
    }

    #[test]
    fn test_mul() {
        let mut cpu = CPU {
            current_operation: 0x1012,
            registers: [0; 16],
            memory: [0; 256],
            program_counter: 0,
            call_stack: Vec::new(),
        };

        cpu.registers[0] = 10;
        cpu.registers[1] = 20;

        cpu.execute();

        assert_eq!(cpu.registers[2], 200);
    }
}
