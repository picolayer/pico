Rotating the staging webhook token takes about 5 minutes:

1. **Create a new token**
   ```sh
   acme tokens create --env staging --name webhook
   ```
   Keep the new token value handy, and note the ID of the old token. You'll need it in step 5.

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
   The pods take 1–2 minutes to come back.

4. **Check that it's healthy**
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200 before you continue.

5. **Revoke the old token**
   ```sh
   acme tokens revoke <old-id>
   ```
   ⚠️ Only do this after step 4 passes. If you revoke the old token before the new one is confirmed working, the webhook will stop working.
