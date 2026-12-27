le() {
    case "$-" in
        *x*)
            set +x
            local __le_status=0
            _le_load "$@" || __le_status=$?
            set -x
            return "$__le_status"
            ;;
        *) _le_load "$@" ;;
    esac
}

_le_load() {
    case "${1-}" in
        -h|--help|-V|--version|--shell-init)
            command le "$@"
            return
            ;;
    esac

    local __le_payload __le_summary __le_newline='
'
    __le_payload=$(command le --format records "$@") || return
    case "$__le_payload" in
        '') return 0 ;;
        LE2"$__le_newline"?*) __le_payload=${__le_payload#*"$__le_newline"} ;;
        *) printf '%s\n' 'le: invalid export payload' >&2; return 1 ;;
    esac
    __le_summary=${__le_payload%%"$__le_newline"*}
    case "$__le_payload" in
        *"$__le_newline"*) __le_payload=${__le_payload#*"$__le_newline"} ;;
        *) __le_payload= ;;
    esac

    if [ -n "${ZSH_VERSION-}" ]; then
        builtin zmodload zsh/parameter || return
    fi
    _le_exports "$__le_payload" validate || return
    if [ -z "${BASH_VERSION-}${ZSH_VERSION-}" ]; then
        if ! (_le_exports "$__le_payload" apply) 2>/dev/null; then
            printf '%s\n' 'le: this shell rejected an environment assignment' >&2
            return 1
        fi
    fi
    _le_exports "$__le_payload" apply || return
    printf '%s\n' "$__le_summary" >&2
}

_le_exports() {
    local __le_remaining="$1" __le_mode="$2" __le_record __le_key __le_value
    while [ -n "$__le_remaining" ]; do
        __le_record=${__le_remaining%%"$__le_newline"*}
        case "$__le_remaining" in
            *"$__le_newline"*) __le_remaining=${__le_remaining#*"$__le_newline"} ;;
            *) __le_remaining= ;;
        esac
        __le_key=${__le_record%%=*}
        if [ "$__le_mode" = validate ]; then
            _le_check_key "$__le_key" || return
        else
            __le_value=$(printf '%b.' "${__le_record#*=}") || return
            if ! export "$__le_key=${__le_value%.}" 2>/dev/null; then
                printf 'le: could not export %s\n' "$__le_key" >&2
                return 1
            fi
        fi
    done
}

_le_check_key() {
    local __le_key="$1" __le_attrs
    case "$__le_key" in
        ''|[!A-Za-z_]*|*[!A-Za-z0-9_]*|__le_*)
            printf 'le: unsupported environment variable name %s\n' "$__le_key" >&2
            return 1
            ;;
    esac
    if [ -n "${BASH_VERSION-}" ]; then
        __le_attrs=$(builtin declare -p -- "$__le_key" 2>/dev/null) || return 0
        case "$__le_attrs" in
            "declare -- "*|"declare -x "*) return 0 ;;
        esac
    elif [ -n "${ZSH_VERSION-}" ]; then
        __le_attrs=${parameters[$__le_key]-}
        case "$__le_attrs" in
            *readonly*) ;;
            ''|scalar*) return 0 ;;
        esac
    else
        return 0
    fi
    printf 'le: %s is read-only or has a non-string shell type\n' "$__le_key" >&2
    return 1
}
