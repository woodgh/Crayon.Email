# Cloudflare Domain Connect for Crayon Email

Submit crayon.email.mail.json to the Domain-Connect/Templates repository. After merge, request onboarding from domain-connect@cloudflare.com, providing the merged template URL, the Crayon logo, and the TXT hostname below. There are no proxyable address records in this template.

Run `sudo sh domain-connect/prepare-key.sh` on the VPS. It creates a dedicated RSA signing key at `/etc/crayon-mail/domain-connect/dc1.der` on first use and reuses it on subsequent runs. Publish each printed line as a separate TXT record with the same name `dc1.domainconnect` in the crayon.email zone.

After onboarding, add this bind mount to the existing mailserver volumes and set the environment variable shown below. The container runs as UID 10001. Recreate the service after setting the variable.

```yaml
volumes:
  - /etc/crayon-mail/domain-connect/dc1.der:/run/secrets/domain-connect.der:ro
environment:
  CRAYON_DOMAIN_CONNECT_KEY_FILE: /run/secrets/domain-connect.der
```

The logo attachment is [the existing Crayon SVG](../frontend/src/design/assets/crayon-favicon.svg). Send [the onboarding request](onboarding-email.md) after the upstream PR is merged and the public key is visible in DNS.

The signed link opens Cloudflare's approval screen for the selected domain. The link requests the receive and send groups together. Approval can replace existing MX records. The server signs with both RSA-2048 and Ed25519 DKIM keys because major receivers do not verify Ed25519 yet. SPF uses SPFM merging. The server includes the DMARC group only when its resolver reports a missing policy. Returning to the app does not prove DNS ownership or successful publication. Use the DNS verification results to confirm the records.

[Cloudflare onboarding guide](https://developers.cloudflare.com/dns/reference/domain-connect/)
