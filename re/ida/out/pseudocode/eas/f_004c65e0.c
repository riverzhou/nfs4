char *__usercall sub_4C65E0@<eax>(int a1@<eax>)
{
  int v1; // edx

  if ( dword_78477C - 1 > a1 )
    v1 = a1;
  else
    v1 = dword_78477C - 2;
  return (char *)&unk_784780 + 18 * v1;
}
