struct CPU {
    current_operation: u16,
    registers: [u8; 16],
    memory: [u16; 256],
    program_counter: usize,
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
    };

    // R2 = 30, R3 = 50, R4 = 80

    cpu.memory[0] = 0x0012;
    cpu.memory[1] = 0x2004;
    cpu.memory[2] = 0x0213;
    cpu.memory[3] = 0x0324;
    cpu.memory[4] = 0xF000;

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
    println!("R5 {}", cpu.registers[5]);
}
