struct Spell {
    name: String,
    cost: u32,
    uses: u32,
}
struct Wizard {
    spells: Vec<Spell>,
    mana: u32,
}
impl Wizard {
    fn new(mana: u32) -> Self {
        Wizard {
            spells: vec![], mana
        }
    }
    fn add_spell(&mut self, spell: Spell) {
        self.spells.push(spell);
    }
    fn cast_spell(&mut self, name: &str) {
        let mut spell_idx = None;
        for idx in 0..self.spells.len() {
            if self.spells[idx].name == name {
                spell_idx = Some(idx);
                break;
            }
        }
        let Some(idx) = spell_idx else {
            println!("Spell {} not found!",name);
            return;
        };
        let spell = &mut self.spells[idx];
        if self.mana >= spell.cost {
            self.mana -= spell.cost;
            spell.uses -= 1;
            println!("Casting {}, mana left: {}, uses left: {}",spell.name, self.mana, spell.uses);
            if spell.uses == 0 {
                self.spells.remove(idx);
            }
        } else {
            println!("Not enough mana to cast spell: {}", spell.name);
        }
    }
}
fn main() {
    let mut merlin = Wizard::new(100);
    let fireball = Spell { name: String::from("Fireball"), cost: 10, uses: 2};
    merlin.add_spell(fireball);
    merlin.cast_spell("Fireball");
    merlin.cast_spell("FrozenOrb");
}
