#!/bin/bash

counter=1;

for f in sources/*.wav sources/*.mp3; do
    ffmpeg -y -i "$f" -ac 1 -ar 16000 -af "highpass=f=250, equalizer=f=3000:g=3, acompressor=ratio=4:attack=5:release=100:makeup=3,alimiter=limit=0.89:level=0" -f s16le assets/phrase$counter.raw;
    echo "Phrase $counter modifiee"
    ((counter++))
done