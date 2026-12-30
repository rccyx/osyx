#include "printable.hpp"

#include <QString>

namespace warden {

QString printable(QString text)
{
  for (auto& letter : text) {
    if (!letter.isPrint() && !letter.isSurrogate() && letter != u'\n') {
      letter = u'?';
    }
  }
  return text;
}

}
