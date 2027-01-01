@ollama_models = ollama list 2>/dev/null | awk 'NR>1{print $1}'
@keytype = printf 'ed25519\nrsa\necdsa\n'

ollama : Run local models
 run @ollama_models : Chat with a model
 pull @none : Download a model
 list : List downloaded models
 ps : List loaded models
 show @ollama_models : Show model details
 stop @ollama_models : Unload a model
 rm @ollama_models : Delete a model
 serve : Start the server

ssh-keygen : Manage SSH keys
 !-t ed25519 -C '|' : New modern key
 -t @keytype : Key type
 -C @none : Comment
 -f @files : Key file
 -p : Change passphrase
 -l : Show fingerprint

ffmpeg : Convert audio and video
 !-i | -c:v libx264 -crf 23 output.mp4 : Convert to MP4
 !-i | -vf scale=1280:-2 output.mp4 : Resize to 720p
 !-i | -vn audio.mp3 : Extract audio
 !-i | -ss 00:00:00 -t 10 -c copy clip.mp4 : Cut a clip

openssl : Keys and certificates
 !rand -hex 32 : Random secret
 !x509 -noout -text -in | : Inspect a certificate
 !req -x509 -newkey rsa:4096 -nodes -days 365 -keyout key.pem -out cert.pem : Self-signed certificate
