Rotating the staging webhook token takes about 5 minutes and has 5 steps. Run them in order.

1. Create the new token: `acme tokens create --env staging --name webhook`
2. Store it in Secrets Manager: `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart the webhook: `kubectl rollout restart deploy/webhook -n staging`. The pods take 1 to 2 minutes to come back.
4. Check the webhook: `curl -fsS https://staging.example.com/webhook/health`. It must return 200.
5. Revoke the old token: `acme tokens revoke <old-id>`

Revoke the old token only after step 4 passes. If you revoke it earlier, the webhook stops working.
