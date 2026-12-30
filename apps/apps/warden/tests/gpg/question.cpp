#include "gpg/question.hpp"

#include "harness/check.hpp"

#include <QString>
#include <QStringList>

namespace {
using warden::gpg::choices;
using warden::gpg::Kind;
using warden::gpg::placeholder;
using warden::gpg::Question;
using warden::gpg::reason;
using warden::gpg::title;

Question signing()
{
  Question question;
  question.app = "git";
  question.description =
      "Please enter the passphrase to unlock the OpenPGP secret key:\n"
      "\"Jean-François Jardie (réseau) <jardie@example.com>\"\n"
      "4096-bit RSA key, ID 3AA5C34371567BD2,\ncreated 2023-01-04.\n";
  question.prompt = "Passphrase:";
  return question;
}

void key_is_shown_short_with_its_owner()
{
  check(title(signing()) == "git needs your GPG key");
  check(reason(signing()) ==
        QString("Jean-François Jardie (réseau) <jardie@example.com>\nrsa4096, "
                "3AA5C34371567BD2"));
}

void other_key_types_have_no_size()
{
  auto question = signing();
  question.description.replace("4096-bit RSA", "255-bit EDDSA");
  check(reason(question).endsWith("\neddsa, 3AA5C34371567BD2"));
}

void other_questions_keep_their_words()
{
  auto question = signing();
  question.description.replace("unlock", "export");
  check(title(question) == "git needs your GPG password");
  check(reason(question).startsWith("Please enter the passphrase to export"));
  check(reason(question).contains("3AA5C34371567BD2"));
}

void nameless_app_still_reads_well()
{
  auto question = signing();
  question.app.clear();
  check(title(question) == "An app needs your GPG key");
}

void hidden_characters_are_visible()
{
  auto question = signing();
  question.app = "gi\u202et";
  question.description = "Enter\u202e it";
  check(title(question).startsWith("gi?t ") && reason(question) == "Enter? it");
}

void wrong_password_counts_down()
{
  auto question = signing();
  question.error = "Bad Passphrase (try 2 of 3)";
  check(placeholder(question) == "Wrong, 2 tries left");
  check(!reason(question).contains("Bad"));
  question.error = "Bad Passphrase (try 3 of 3)";
  check(placeholder(question) == "Wrong, last try");
}

void unknown_problems_are_shown_as_they_are()
{
  auto question = signing();
  question.error = "Passphrase too long (try 2 of 3)";
  check(reason(question).startsWith(
      "Passphrase too long (try 2 of 3)\nJean-François"));
  check(placeholder(question) == "GPG password");
}

void card_asks_for_its_pin()
{
  auto question = signing();
  question.prompt = "Admin PIN:";
  check(placeholder(question) == "Admin PIN");
}

void new_password_says_so()
{
  Question question;
  question.app = "gpg";
  question.description = "Please enter the passphrase to\nprotect your new key";
  question.repeat = true;
  check(title(question) == "gpg needs a new password");
  check(placeholder(question) == "New password");
}

void deleting_a_key_is_named()
{
  auto question = signing();
  question.kind = Kind::choice;
  question.description.replace("Please enter the passphrase to unlock",
                               "Do you really want to permanently delete");
  question.yes = "Delete key";
  question.cancel = "No";
  check(title(question) == "git wants to delete a secret key");
  check(choices(question) == QStringList{"Delete key", "No"});
}

void warning_is_not_called_a_question()
{
  Question question;
  question.app = "gpg";
  question.kind = Kind::choice;
  question.description = "Warning: You have entered an insecure passphrase.";
  check(title(question) == "gpg has a warning");
  question.kind = Kind::message;
  check(title(question) == "gpg has a warning");
}

void anything_else_is_just_said()
{
  Question question;
  question.app = "gpg";
  question.kind = Kind::choice;
  question.description = "Please insert the card with serial number 0006 1234";
  check(title(question) == "gpg says");
}

void buttons_lose_their_shortcut_marks()
{
  Question question;
  question.kind = Kind::choice;
  check(choices(question) == QStringList{"Yes", "No"});
  question.yes = "_Yes";
  question.no = "Keep a__b";
  check(choices(question) == QStringList{"Yes", "Keep a_b"});
  question = {};
  question.kind = Kind::message;
  check(choices(question) == QStringList{"OK"});
  check(choices(signing()).isEmpty());
}
}

int main()
{
  key_is_shown_short_with_its_owner();
  other_key_types_have_no_size();
  other_questions_keep_their_words();
  nameless_app_still_reads_well();
  hidden_characters_are_visible();
  wrong_password_counts_down();
  unknown_problems_are_shown_as_they_are();
  card_asks_for_its_pin();
  new_password_says_so();
  deleting_a_key_is_named();
  warning_is_not_called_a_question();
  anything_else_is_just_said();
  buttons_lose_their_shortcut_marks();
}
