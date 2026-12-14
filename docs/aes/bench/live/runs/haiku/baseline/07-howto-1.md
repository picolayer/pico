Rotating the staging webhook token takes about 5 minutes. Revoke the old token last, only after the health check passes, or the webhook will stop working.

1. **Create a new token:**
   ```sh
   acme tokens create --env staging --name webhook
   ```
   Copy the token it prints. You'll need it in the next step.

2. **Store the new token in Secrets Manager:**
   ```sh
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```
   Replace `<new-token>` with the value from step 1.

3. **Restart the webhook deployment so it picks up the new token:**
   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **Confirm the webhook is healthy:**
   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return HTTP 200 before you continue. If it doesn't, don't revoke the old token. Check the pod status and logs first.

5. **Revoke the old token:**
   ```sh
   acme tokens revoke <old-id>
   ```
   Replace `<old-id>` with the ID of the token you're retiring.
