Rotating the staging webhook token takes about 5 minutes. Run these in order:

1. **Create the new token:**
   ```
   acme tokens create --env staging --name webhook
   ```
   Copy the token it prints. You'll need it in the next step.

2. **Store the new token in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```
   Replace `<new-token>` with the value from step 1.

3. **Restart the webhook deployment so it picks up the new token:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **Check that the webhook is healthy:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return HTTP 200 before you continue.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   Replace `<old-id>` with the ID of the token you're replacing. Only do this after step 4 passes. If you revoke the old token first, the webhook will stop working until the restart finishes.
