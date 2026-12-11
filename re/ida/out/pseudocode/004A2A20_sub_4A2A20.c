int __usercall sub_4A2A20@<eax>(int a1@<eax>)
{
  int v1; // ecx
  int result; // eax
  int v3; // ecx
  _BYTE v4[8]; // [esp+4h] [ebp-20h] BYREF
  int i; // [esp+Ch] [ebp-18h]
  int v6; // [esp+10h] [ebp-14h]
  int j; // [esp+14h] [ebp-10h]
  float v8; // [esp+18h] [ebp-Ch]
  int v9; // [esp+1Ch] [ebp-8h]
  int v10; // [esp+20h] [ebp-4h]

  v9 = a1;
  v6 = 0;
  j = 0;
  v10 = 21;
  for ( i = 0; i < v10; ++i )
  {
    sprintf_(v4, "PB%02d", i);
    v6 = sub_47EE80(v1, v4);
    while ( j < v10 && sub_4A2910() == 0 )
      ++j;
    if ( j >= v10 )
    {
      sub_44F140(14, 1, aDoneWithCars);
      break;
    }
    sub_473580();
    sub_496780();
    v8 = sub_472560();
    if ( v8 < dbl_597CED )
      v8 = 0.1;
    sub_4966E0(LODWORD(v8));
    ++j;
    *(_BYTE *)(v6 + 8) &= 0x7Eu;
  }
  for ( j = i; ; ++j )
  {
    result = j;
    if ( j >= v10 )
      break;
    sprintf_(v4, "PB%02d", j);
    v6 = sub_47EE80(v3, v4);
    *(_BYTE *)(v6 + 8) |= 0x80u;
  }
  return result;
}
