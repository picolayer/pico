Rotating the staging webhook token takes about 5 minutes:

1. **Create a new token**
   ```sh
   acme tokens create --env staging --name webhook
   ```
   Note both the new token value and the **old token's ID**, which you'll need in step 5.

2. **Store it in Secrets Manager**
   ```sh
   aws secretsmanager put-secret-value \
     --secret-id staging/webhook-token \
     --secret-string <new-token>
   ```

3. **Restart the webhook so it picks up the new secret**
   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods take 1–2 minutes to come back.

4. **Verify it's healthy**
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200. If it doesn't, stop and investigate. The old token is still valid, so nothing is broken yet.

5. **Revoke the old token**
   ```sh
   acme tokens revoke <old-id>
   ```
   ⚠️ Do this **only after step 4 passes**. Revoking earlier will make the webhook stop working.
