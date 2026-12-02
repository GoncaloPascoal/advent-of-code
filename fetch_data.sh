#!/bin/bash

red="\033[1;31m"
green="\033[1;32m"
blue="\033[1;34m"
yellow="\033[1;33m"
nc="\033[0m"

function echo_color {
    echo -e "$1$2${nc}"
}

year=$1

if [[ -z $year ]]; then
    echo "Usage: $0 YEAR"
    exit 1
fi

current_year=$(date +%Y)
current_month=$(date +%-m)
current_day=$(date +%-d)

if [[ $year -lt 2015 || $year -gt $current_year ]]; then
    echo_color $red "Invalid year: $year"
    exit 1
fi

if [[ -f .env ]]; then
    echo_color $blue "Reading environment variables from .env file..."
    source .env
fi

if [[ -z $SESSION_COOKIE ]]; then
    echo_color $red "SESSION_COOKIE enviroment variable must be set"
    exit 1
fi

if [[ $year -ge 2025 ]]; then
    days=12
else
    days=25
fi

if [[ $year -eq $current_year ]]; then
    if [[ $current_month -ne 12 ]]; then
        echo_color $red "It's not December yet, come back later!"
        exit 1
    else
        # Do not make requests for future puzzles
        days=$(($current_day > $days ? $days : $current_day))

        # Puzzles unlock at 5 AM GMT
        if [[ 10#$(date +%H%M) -lt 500 ]]; then
            ((days--))
        fi
    fi
fi

mkdir -p "data/$year"

for day in $(seq 1 $days); do
    file=data/$year/day$(printf "%02d" $day).txt

    if [[ -f $file ]]; then
        echo_color $yellow "Day $day input file already exists, skipping..."
    else
        curl -s -b session=$SESSION_COOKIE https://adventofcode.com/$year/day/$day/input -o $file
        echo_color $green "Downloaded day $day input file"

        # Prevent rate limiting
        sleep 0.25
    fi
done
