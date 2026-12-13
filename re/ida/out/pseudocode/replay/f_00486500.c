// string '%sreplay.%s' @ 0059634b
int __usercall sub_486500@<eax>(const char *a1@<eax>, int a2@<ecx>)
{
  const char *v2; // eax
  int v3; // ecx
  int v4; // ecx
  char *v5; // edi
  char *v6; // esi
  char v7; // al
  char v8; // al
  const char *v9; // eax
  int result; // eax
  const char *v11; // [esp-4h] [ebp-218h]
  _BYTE v12[256]; // [esp+0h] [ebp-214h] BYREF
  _BYTE v13[256]; // [esp+100h] [ebp-114h] BYREF
  int v14; // [esp+200h] [ebp-14h]
  int i; // [esp+204h] [ebp-10h]
  int v16; // [esp+208h] [ebp-Ch]
  int v17; // [esp+20Ch] [ebp-8h]
  const char *v18; // [esp+210h] [ebp-4h]

  v18 = a1;
  v16 = 0;
  v17 = sub_489520(a2);
  sub_488FB0();
  v2 = (const char *)sub_4FC9D0();
  sprintf_(v13, "%sreplay.%s", v2, aRp4_5);
  if ( strcmp_(v3, aRp4_6) == 0 && sub_547DE0() != 0 )
  {
    v5 = v12;
    v6 = (char *)sub_530080(v4);
    do
    {
      v7 = *v6;
      *v5 = *v6;
      if ( v7 == 0 )
        break;
      v8 = v6[1];
      v6 += 2;
      v5[1] = v8;
      v5 += 2;
    }
    while ( v8 != 0 );
    sub_489410();
    sub_489200(v12, v14);
  }
  v11 = v18;
  v9 = (const char *)sub_4FC9D0();
  sprintf_(v13, "%sSaves\\*.%s", v9, v11);
  for ( i = sub_54AC30(); i != 0; i = sub_54AB80() )
  {
    sub_486A50();
    sub_489410();
    sub_489200(i, v14);
    if ( ++v16 >= 200 )
      break;
  }
  result = sub_487C50();
  if ( result != 0 )
  {
    result = sub_487C50();
    if ( result < v17 )
      return sub_489580();
  }
  return result;
}
