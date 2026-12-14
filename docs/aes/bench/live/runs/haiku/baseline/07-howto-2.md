Rotating the staging webhook token takes about 5 minutes. Before you start, note the ID of the current token so you can revoke it at the end.

1. **Create the new token:**
   ```
   acme tokens create --env staging --name webhook
   ```
   Copy the token it prints.

2. **Store it in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```
   Replace `<new-token>` with the value from step 1. To keep the token out of your shell history, put it in a file and pass `--secret-string file://path/to/token`.

3. **Restart the webhook deployment:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **Check the health endpoint:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   It should return 200. Don't go on until it does.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   Only do this after step 4 passes. Revoking earlier will break the webhook while the pods still use the old token.
