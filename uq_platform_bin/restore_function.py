path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    lines = f.readlines()

# Fonction CORRECTE à insérer
correct_function = (
    '    /// Paiement atomique du contenu (7 transferts)\n'
    '    pub fn atomic_content_payment(\n'
    '        &self,\n'
    '        creator_id: &str,\n'
    '        creator_amount: u128,\n'
    '        treasury: u128, fees: u128, rewards: u128,\n'
    '        savings: u128, credit: u128, shield: u128\n'
    '    ) -> Result<(), String> {\n'
    '        let mut data = self.data.lock().unwrap();\n'
    '        let cases = [\n'
    '            ("creator", creator_amount),\n'
    '            ("Treasury", treasury),\n'
    '            ("Fees", fees),\n'
    '            ("Rewards", rewards),\n'
    '            ("Savings", savings),\n'
    '            ("Credit", credit),\n'
    '            ("Shield", shield),\n'
    '        ];\n'
    '        \n'
    '        for (case_name, amount) in cases.iter() {\n'
    '            if let Some(case) = data.six_cases.iter_mut().find(|c| c.name == *case_name) {\n'
    '                case.balance = case.balance.saturating_add(*amount as u64);\n'
    '            }\n'
    '        }\n'
    '        \n'
    '        drop(data);\n'
    '        self.save();\n'
    '        Ok(())\n'
    '    }\n'
)

# Remplacer les lignes 1178-1204 (index 1177 à 1203)
new_lines = lines[:1177] + [correct_function] + lines[1204:]

with open(path, 'w', encoding='utf-8') as f:
    f.writelines(new_lines)

print('Fonction restaurée')
