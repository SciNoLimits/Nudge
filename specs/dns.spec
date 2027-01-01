@iface = ip -o link show 2>/dev/null | awk -F': ' '{print $2}' | cut -d@ -f1

resolvectl : System DNS resolver
 > Inspect DNS configuration and query the system resolver.
 = resolvectl <command>
 status : Show DNS configuration
 query @none : Resolve hostname
 statistics : Show resolver statistics
 flush-caches : Clear DNS cache
 reset-server-features : Reset server capabilities
 dns @iface : Set DNS servers
 domain @iface : Set search domains

dig : DNS lookup
 > Query DNS servers and inspect DNS records.
 = dig [@server] domain [type]
 A : IPv4 address
 AAAA : IPv6 address
 MX : Mail exchange
 NS : Name servers
 TXT : Text records
 CNAME : Canonical name
 SOA : Start of authority
 PTR : Reverse lookup
 -x @none : Reverse IP lookup
 +short : Short output
 +trace : Trace DNS delegation
 +noall : Suppress default output
 +answer : Show answer section
 +tcp : Use TCP
 +dnssec : Request DNSSEC records

nslookup : DNS lookup utility
 > Query DNS records using DNS servers.
 = nslookup [options] domain [server]
 -type=A : IPv4 record
 -type=AAAA : IPv6 record
 -type=MX : Mail record
 -type=NS : Name server record
 -type=TXT : Text record
 -type=PTR : Reverse lookup

host : DNS lookup
 > Perform simple DNS lookups.
 = host [options] domain [server]
 -t @none : Record type
 -a : All record types
 -v : Verbose output
 -4 : IPv4 only
 -6 : IPv6 only

whois : Domain information
 > Look up domain registration and ownership information.
 = whois domain
