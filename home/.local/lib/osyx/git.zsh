_git_primary_remote() {
  if git remote | grep -qx upstream; then
    print upstream
  else
    print origin
  fi
}

_git_default_base_ref() {
  local remote=${1:-$(_git_primary_remote)} ref
  if git symbolic-ref -q --short "refs/remotes/$remote/HEAD" 2>/dev/null; then
    return 0
  fi
  for ref in "remotes/$remote/main" "remotes/$remote/master" heads/main heads/master; do
    if git show-ref --verify --quiet "refs/$ref"; then
      print -r -- "${ref#*/}"
      return 0
    fi
  done
  return 1
}
