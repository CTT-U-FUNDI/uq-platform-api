path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

if 'verify_account_credentials' not in content:
    # Trouver un point d'insertion (avant la derniere accolade)
    last_brace = content.rfind('}')
    
    new_function = '''
    // ═══════════════════════════════════════════════════════════════
    // VERIFIER CREDENTIALS (email + password)
    // Retourne : Option<(is_owner, next_step)>
    // ═══════════════════════════════════════════════════════════════

    /// Verifie si un compte existe avec ces identifiants
    /// Retourne Some((is_owner, next_step)) ou None
    pub fn verify_account_credentials(
        &self,
        number: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<Option<(bool, String)>, String> {
        let conn = self.sqlite_pool.get().map_err(|e| e.to_string())?;

        let result: Result<(String, String, String), _> = conn.query_row(
            \"SELECT uq_number, uq_email, status FROM accounts WHERE uq_number = ?1 AND uq_email = ?2 AND password_hash = ?3\",
            rusqlite::params![number, email, password_hash],
            |row| Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            )),
        );

        match result {
            Ok((uq_number, _uq_email, status)) => {
                if status != \"active\" {
                    return Ok(None);
                }

                // Detecter si c'est le proprietaire
                let is_owner = uq_number == \"UQ-00000001\" || uq_number == \"UQ-266335331\";

                let next_step = if is_owner {
                    \"unlock\".to_string()
                } else {
                    \"2fa\".to_string()
                };

                Ok(Some((is_owner, next_step)))
            },
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }
'''
    
    content = content[:last_brace] + new_function + content[last_brace:]
    
    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    print('OK - Fonction verify_account_credentials ajoutee')
else:
    print('DEJA - Fonction existe')
