#ifndef WARDEN_POLKIT_REFUSAL_HPP
#define WARDEN_POLKIT_REFUSAL_HPP

#include <QString>

namespace warden::polkit {

void note_refusal(const QString& pid);

}

#endif
