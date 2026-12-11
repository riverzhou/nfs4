int sub_47D500()
{
  int v0; // ecx
  int v1; // eax
  int v2; // ecx

  if ( word_82650C == 0 )
    sub_47D4C0();
  if ( dword_68C810 != dword_68C80C )
  {
    dword_68C80C = dword_68C810;
    sub_47D370();
  }
  if ( dword_7C4BF4 == 1 || dword_7C4BF4 == 2 )
    *(_DWORD *)(sub_47EE80(dword_7C4BF4, aMainOpponentBu_0) + 28) = aOpcars;
  else
    *(_DWORD *)(sub_47EE80(dword_7C4BF4, aMainOpponentBu_1) + 28) = 0;
  v1 = sub_47EE80(v0, aAssistsButton_0);
  sub_47EE80(v1, aAssists_1);
  sub_48FA30(v2, v2);
  return 0;
}
