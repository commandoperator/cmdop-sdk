"""The previews the owner's machines offer, read through the server; no machine call.
Needs a token the owner granted http ("Open your previews"); a read-only token is refused with `denied`."""

import cmdop

with cmdop.connect() as client:
    previews = client.previews_list(deadline=15)
    print(f"{len(previews)} previews")
    for p in previews:
        if not p.name or not p.url.startswith("https://"):
            raise SystemExit("previews_list gave a preview without a name or address")
        where = p.machine.name + ("" if p.machine.online else ", offline")
        print(f"  {p.name}: port {p.port} on {where}, {p.visibility}, {p.signed_in} signed in")
    # client.preview_open(name=...) returns a one-time sign-in link for your own browser. It is a secret:
    # open it, never print or log it.
