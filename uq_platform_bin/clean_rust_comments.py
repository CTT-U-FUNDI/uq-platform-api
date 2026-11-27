path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Trouver le batch SQL (entre execute_batch(" et ")?;)
import re

# Pattern pour trouver le batch
start_marker = 'conn.execute_batch("'
end_marker = '")?;'

start = content.find(start_marker)
if start < 0:
    print('Batch introuvable')
else:
    start += len(start_marker)
    end = content.find(end_marker, start)
    
    if end < 0:
        print('Fin batch introuvable')
    else:
        batch = content[start:end]
        
        # Compter les lignes avec commentaires Rust
        lines = batch.split('\n')
        cleaned = []
        removed = 0
        
        for line in lines:
            stripped = line.strip()
            # Supprimer les lignes qui sont des commentaires Rust (// ...)
            if stripped.startswith('//'):
                removed += 1
                continue
            cleaned.append(line)
        
        new_batch = '\n'.join(cleaned)
        content = content[:start] + new_batch + content[end:]
        
        with open(path, 'w', encoding='utf-8') as f:
            f.write(content)
        
        print(f'Commentaires Rust // supprimes : {removed}')
