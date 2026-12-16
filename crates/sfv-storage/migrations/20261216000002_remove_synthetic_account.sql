-- The current auth snapshot cannot establish ownership of historical claims or cache rows.
-- Preserve referenced records rather than cascading away independently imported entitlements.
DELETE FROM universal_accounts
WHERE id = 'steam-legacy-account'
  AND store_id = 'steam'
  AND NOT EXISTS (
      SELECT 1 FROM universal_entitlements
      WHERE account_id = universal_accounts.id
  )
  AND NOT EXISTS (
      SELECT 1 FROM store_capabilities
      WHERE account_id = universal_accounts.id
  );
