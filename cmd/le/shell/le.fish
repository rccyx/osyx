function le
    set -l fish_trace
    if contains -- "$argv[1]" -h --help -V --version --shell-init
        command le $argv
        return $status
    end
    set -l payload (command le --format records $argv)
    or return $status

    if not set -q payload[1]
        return 0
    end
    if test "$payload[1]" != LE2; or not set -q payload[2]
        printf '%s\n' 'le: invalid export payload' >&2
        return 1
    end
    set -l summary "$payload[2]"
    set -e payload[1..2]
    for record in $payload
        set -l fields (string split -m 1 -- '=' "$record")
        set -l value (printf '%b' "$fields[2]" | string collect -Na)
        if not set -gx -- "$fields[1]" "$value" 2>/dev/null
            printf 'le: could not export %s\n' "$fields[1]" >&2
            return 1
        end
    end
    printf '%s\n' "$summary" >&2
end
