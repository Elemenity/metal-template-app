#!/usr/bin/env python3

# python webserver with CORS allowed
from http.server import HTTPServer, SimpleHTTPRequestHandler as H
c = type('CORS', (H,), {'end_headers': lambda s: [s.send_header('Access-Control-Allow-Origin', '*'), H.end_headers(s)]});
print("Starting server at 127.0.0.1:8000...")
HTTPServer(('127.0.0.1', 8000), c).serve_forever()

