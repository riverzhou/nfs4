// string 'SAVE_REPLAY' @ 00597500
int __usercall sub_495FF0@<eax>(int a1@<eax>)
{
  int *v2; // [esp+4h] [ebp-8h]

  v2 = sub_47EE80(a1, (int)aSaveReplay_0);
  if ( dword_7C4BEC != 1 )
    *((_WORD *)v2 + 7) = 260;
  if ( sub_513030() != 0 )
  {
    *((_BYTE *)v2 + 8) &= ~1u;
    v2[33] = (int)sub_495840;
  }
  else
  {
    *((_BYTE *)v2 + 8) |= 1u;
  }
  return 0;
}
