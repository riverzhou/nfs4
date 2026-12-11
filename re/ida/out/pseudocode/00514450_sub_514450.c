int __usercall sub_514450@<eax>(int a1@<eax>)
{
  int v1; // edx
  int v2; // ecx
  int v3; // edx
  char *v4; // esi
  char *v5; // edi
  char v6; // al
  char v7; // al
  char *v8; // esi
  __int16 *v9; // edi
  char v10; // al
  char v11; // al
  int v13; // [esp+4h] [ebp-8h]

  sub_492550(a1);
  v13 = sub_47EE80(v2, v1);
  if ( v13 == 0 || *(_DWORD *)(v13 + 172) == 0 )
    return 0;
  dword_8526AC = v13;
  sub_547C8C();
  v3 = *(_BYTE *)(v13 + 158) != 0 ? 2 : 3;
  sub_4E5630(dword_8526AC, v3);
  dword_8526AC = 0;
  if ( byte_85292C == 0 || (unsigned __int8)sub_480190() != 0 )
    return 0;
  sub_517920();
  if ( sub_517470() != 0 )
    sub_517360();
  while ( sub_517470() != 0 )
  {
    if ( sub_517890() != 0 )
    {
LABEL_28:
      sub_517980();
      return 0;
    }
  }
  v4 = &byte_85292C;
  v5 = &byte_7C4B30;
  do
  {
    v6 = *v4;
    *v5 = *v4;
    if ( v6 == 0 )
      break;
    v7 = v4[1];
    v4 += 2;
    v5[1] = v7;
    v5 += 2;
  }
  while ( v7 != 0 );
  v8 = &byte_85292C;
  v9 = &word_853570;
  dword_85356C = dword_852960;
  do
  {
    v10 = *v8;
    *(_BYTE *)v9 = *v8;
    if ( v10 == 0 )
      break;
    v11 = v8[1];
    v8 += 2;
    *((_BYTE *)v9++ + 1) = v11;
  }
  while ( v11 != 0 );
  dword_853568 = 0;
  sub_517360();
  while ( sub_517470() == 0 )
  {
    if ( dword_853568 != 0 )
    {
      sub_517980();
      sub_517680();
      return 0;
    }
    if ( sub_517890() != 0 )
    {
      sub_517360();
      goto LABEL_28;
    }
  }
  if ( sub_514FF0() == 0 )
  {
    sub_517980();
    sub_517680();
    return 0;
  }
  dword_852958 = time_();
  sub_517980();
  return 5;
}
