_DWORD *__usercall sub_4EF280@<eax>(_DWORD *a1@<eax>)
{
  int v1; // ecx

  if ( *a1 != 1052692 )
  {
    sub_4EF040();
    qmemcpy(a1, &dword_821C50, 8248);
  }
  sub_4EF080(a1);
  a1[1] = sub_545990(v1, 4 * a1[3] + 132 * a1[2]);
  sub_4EEE40(a1);
  return a1;
}
