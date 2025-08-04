### Resources 
- About [SMTP](https://mailtrap.io/blog/smtp/#What-is-SMTP) protocol
- [RFC5321](https://www.rfc-editor.org/rfc/rfc5321)
- Default SMTP Port: 587

### DevLog

- Dusan: 2025-08-04
    - Napravio sam basic accept loop, da samo prihvata tcp konekcije cita nesto i vraca poruku hello.Sledeca stvar sto bi trebalo da uradimo je da uzmemo taj tcp stream i da probamo da **parsiramo SMTP client HELO poruku**. Za sad **za svaku konekciju cemo da pokrenemo novi thread** koji ce da se bavi tom konekcijom i kada se zavrsi da je ugasi kasnije to mozemo to napraviti malo bolje sa nekim channelima na primer. 


### TODO

These are some things that will imporve the code quality:

- Handle os signals and gracefully shutdown the server
- Add logger librray for better logging

