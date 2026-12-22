# makes a memory bug crash the app, so nobody can use it to take over
function(enable_hardening target)
  target_compile_options(${target} PRIVATE
    # notices when something writes past a buffer on the stack
    -fstack-protector-strong
    # checks sizes in memcpy and friends. it needs optimization, debug has none
    "$<$<NOT:$<CONFIG:Debug>>:-D_FORTIFY_SOURCE=2>")
  # the table of library functions is read only once the app starts
  target_link_options(${target} PRIVATE -Wl,-z,relro -Wl,-z,now)
endfunction()
